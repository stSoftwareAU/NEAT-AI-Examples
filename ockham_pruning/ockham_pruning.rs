//! # Ockham pruning: evolve a network, then let NEAT-AI-Ockham trim it
//!
//! Evolution is good at finding a network that works, but it often leaves behind
//! synapses, and sometimes whole neurons, that no longer help. NEAT-AI-Ockham cleans
//! them up. It is named after Ockham's razor, the idea that the simplest explanation
//! that fits is usually best.
//!
//! 1. **Write the data** for 4-bit even parity: the answer is 1 when an even number of
//!    the four inputs are 1. All 16 cases go in one `.bin` file, the format that every
//!    NEAT-AI tool reads.
//! 2. **Evolve** a creature on it, and **save** the champion as JSON.
//! 3. **Prune.** Ockham tries to remove synapses and neurons, has each candidate scored
//!    on all the data, and keeps a removal only when the score goes up. It never changes
//!    the file it was given.
//! 4. **Compare** the network before and after.
//!
//! Run it with `cargo run --release --example ockham_pruning`.

use std::collections::BTreeMap;
use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Duration;

use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::Creature;
use neat_ai::neat_core::score::{calculate_score, complexity_penalty, compute_score_components};
use neat_ai::random::Numbers;
use neat_ai_ockham::{
    DirectoryScorer, OckhamConfig, ScoreResult, ScorerError, ScorerMode, establish_run,
};
use rust_scorer::cost::CostKind;
use rust_scorer::one_creature::{Memory, mean_error};

/// Parity of four bits has this many cases.
const CASES: usize = 16;

/// How to evolve. `getting_started` explains the other options.
///
/// `trainPerGen` is how many creatures each generation trains with backpropagation as
/// well. That work runs beside the evolution and ends when it ends, so it makes every
/// run different. Without it, the same seed gives the same network each time.
const OPTIONS: &str = r#"{
    "seed": 9,
    "populationSize": 200,
    "trainPerGen": 0,
    "targetError": 0.03,
    "iterations": 1500,
    "timeoutMinutes": 3,
    "discoverySampleRate": -1
}"#;

/// The longest that Ockham may take.
const PRUNING: Duration = Duration::from_secs(60);

fn main() -> Result<(), Box<dyn Error>> {
    println!("✂️  Ockham pruning: evolve a 4-bit even parity network, then trim it\n");
    let folder = Path::new(".ockham-pruning");
    let found = evolve_and_prune(OPTIONS, folder)?;
    println!("\nBefore Ockham: {}", found.before);
    println!("After Ockham:  {}", found.after);
    println!(
        "Changes kept:  {} (one change can remove many parts)",
        found.kept
    );
    println!("Ockham stopped because: {}", found.stopped);
    println!("\nThe champion, the pruned network and Ockham's journal are in");
    println!("{}.", folder.display());
    if found.before.size == found.after.size {
        println!(
            "\nOckham found nothing that it could remove without lowering the score. \
             Evolution had already found a lean network."
        );
    }
    Ok(())
}

/// What the example measures of a network.
struct Network {
    /// Hidden neurons, and synapses.
    size: (usize, usize),
    /// The mean squared error.
    error: f32,
    /// How many of the 16 cases it gets right.
    right: usize,
}

/// A network before and after pruning.
struct Found {
    before: Network,
    after: Network,
    /// How many changes Ockham kept. One can remove many parts.
    kept: u64,
    /// Why Ockham stopped.
    stopped: String,
}

fn evolve_and_prune(options: &str, folder: &Path) -> Result<Found, Box<dyn Error>> {
    // Step 1: the data. Four inputs and the answer, as 32-bit numbers.
    let data = folder.join("data");
    fs::create_dir_all(&data)?;
    let bytes: Vec<u8> = (0..CASES)
        .flat_map(|case| {
            let (inputs, answer) = parity(case);
            inputs.into_iter().chain([answer])
        })
        .flat_map(f32::to_le_bytes)
        .collect();
    fs::write(data.join("training.bin"), bytes)?;

    // Step 2: evolve, starting with no hidden neurons, and save the champion.
    let numbers = Numbers::new(Some(7));
    let first = Creature::new(4, 1, &mut || numbers.next())?;
    let setup = Setup::new(options.parse()?, Judge::Data(data.clone()));
    let ended = evolve(setup, first, Vec::new(), |_| ())?;
    ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    let saved = folder.join("champion.json");
    fs::write(&saved, champion.to_json()?)?;

    // Step 3: prune. Start with an empty folder, so that nothing of an old run stays.
    let output = folder.join("ockham");
    if output.exists() {
        fs::remove_dir_all(&output)?;
    }
    fs::create_dir_all(&output)?;
    let run = establish_run(
        &OckhamConfig {
            creature: saved,
            training_data: data,
            output_dir: output.clone(),
            timeout: PRUNING,
            // Ockham can try a candidate on part of the data first. There are only 16
            // records here, so it always uses all of them.
            screen_sample_rate: None,
            ..OckhamConfig::default()
        },
        &Scorer,
    )?;

    // Step 4: compare.
    let pruned = Creature::from_json(&fs::read_to_string(output.join("best.json"))?)?;
    Ok(Found {
        before: Network::of(&champion)?,
        after: Network::of(&pruned)?,
        kept: run.accepts,
        stopped: run.stop_reason,
    })
}

/// A case's four inputs, and the answer: 1 when an even number of them are 1.
fn parity(case: usize) -> ([f32; 4], f32) {
    let inputs = [0, 1, 2, 3].map(|bit| (case >> bit & 1) as f32);
    let answer = if case.count_ones().is_multiple_of(2) {
        1.0
    } else {
        0.0
    };
    (inputs, answer)
}

/// Ockham has no scorer of its own: it asks for the scores of a folder of candidates.
/// This one works them out as NEAT-AI does: 1, less the error, less a little for every
/// neuron and synapse. So a network that is as good with fewer of them scores higher.
struct Scorer;

/// What a hidden neuron takes off the score. A synapse takes a tenth of it.
const COST_OF_GROWTH: f64 = 1e-7;

impl DirectoryScorer for Scorer {
    fn score_directory(
        &self,
        creatures: &Path,
        data: &Path,
        _mode: ScorerMode,
    ) -> Result<BTreeMap<String, ScoreResult>, ScorerError> {
        score_all(creatures, data).map_err(|cause| ScorerError::Malformed(cause.to_string()))
    }

    fn identity(&self) -> String {
        "the example's own, mean squared error".into()
    }
}

/// The score of every creature in the folder, by file name without its ending.
fn score_all(
    creatures: &Path,
    data: &Path,
) -> Result<BTreeMap<String, ScoreResult>, Box<dyn Error>> {
    let data = [data.join("training.bin")];
    let mut scores = BTreeMap::new();
    for file in fs::read_dir(creatures)? {
        let path = file?.path();
        if path.extension().is_none_or(|ending| ending != "json") {
            continue;
        }
        let creature = Creature::from_json(&fs::read_to_string(&path)?)?;
        let creature = creature.structure();
        let (cost, memory) = (CostKind::Mse, Memory::Cleared);
        let error = mean_error(creature, &data, cost, None, memory, &mut || true)?
            .ok_or("the scoring was stopped")?;
        let parts = compute_score_components(creature)?;
        let version = creature.semantic_version.as_deref();
        let score = ScoreResult {
            score: calculate_score(error, &parts, COST_OF_GROWTH, version)?,
            error,
            complexity_penalty: complexity_penalty(&parts, COST_OF_GROWTH),
            record_count: CASES as u64,
            sample_rate: None,
            gpu_backend: None,
            cost_name: Some("MSE".into()),
            time_taken: 0.0,
        };
        let name = path.file_stem().unwrap_or_default();
        scores.insert(name.to_string_lossy().into_owned(), score);
    }
    Ok(scores)
}

impl Network {
    fn of(creature: &Creature) -> Result<Self, Box<dyn Error>> {
        let structure = creature.structure();
        let size = (
            structure.neurons.len() - structure.output,
            structure.synapses.len(),
        );
        let (mut error, mut right) = (0.0, 0);
        for (inputs, answer) in (0..CASES).map(parity) {
            let given = creature.activate(&inputs)?[0];
            error += (given - answer).powi(2) / CASES as f32;
            right += usize::from((given >= 0.5) == (answer == 1.0));
        }
        Ok(Self { size, error, right })
    }
}

impl std::fmt::Display for Network {
    fn fmt(&self, out: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let (neurons, synapses) = self.size;
        write!(
            out,
            "{neurons} hidden neurons, {synapses} synapses, error {:.4}, {} of {CASES} cases right",
            self.error, self.right
        )
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use neat_ai_examples::seeds::seeds;

    #[test]
    fn ockham_trims_the_champion_and_makes_it_no_worse() {
        let folder = std::env::temp_dir().join(format!("ockham-pruning-{}", std::process::id()));
        // A start that takes long is given up sooner than in the example.
        let options = OPTIONS.replace("1500", "400");
        let mut runs = seeds(&options).map(|options| evolve_and_prune(&options, &folder));
        let found = runs
            .find_map(|found| {
                let found = found.expect("a pruned network");
                let is_solved = found.before.error <= 0.03 && found.after.right == CASES;
                is_solved.then_some(found)
            })
            .expect("a run that solves every case");
        fs::remove_dir_all(folder).expect("the folder goes");
        assert!(found.after.error <= found.before.error, "{}", found.after);
        assert!(found.after.size <= found.before.size, "{}", found.after);
    }

    #[test]
    fn a_first_network_has_no_hidden_neurons() {
        let creature = Creature::new(4, 1, &mut || 0.25).expect("a creature");
        let network = Network::of(&creature).expect("its answers");
        assert_eq!(network.size, (0, 4));
    }
}
