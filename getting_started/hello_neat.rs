//! # Hello NEAT: the smallest complete NEAT-AI program
//!
//! Start here if you have never used NEAT-AI before. This file walks through the
//! five things almost every NEAT-AI program does:
//!
//! 1. **Describe the problem** as a list of records: inputs, and the answer we want
//!    for them.
//! 2. **Create a creature**, NEAT-AI's word for a neural network. A new creature has
//!    random weights, so its answers are noise.
//! 3. **Evolve it.** NEAT-AI breeds a population of variations, keeps those with the
//!    smallest error, and repeats. Each round is a "generation". On the way it can add
//!    neurons and synapses (connections), so the network grows into the shape that the
//!    problem needs.
//! 4. **Use it.** Give it inputs with `activate`, and it gives its answer.
//! 5. **Save and load it.** A creature is plain JSON in a file.
//!
//! The problem is XOR ("exclusive or"): the answer is 1 when exactly one of the two
//! inputs is 1, and 0 otherwise. No straight line separates the 1s from the 0s, so a
//! single S-shaped neuron cannot solve it. Evolution has to grow hidden neurons, or
//! give a neuron a "squash" function of another shape. That is why XOR is the classic
//! first test.
//!
//! Run it with `cargo run --release --example getting_started`.

use std::error::Error;
use std::fs;
use std::path::Path;

use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::{Creature, TrainingRecord};
use neat_ai::random::Numbers;

/// Step 1: the four rows of XOR. Two inputs, and the answer to them.
const XOR: [([f32; 2], f32); 4] = [
    ([0.0, 0.0], 0.0),
    ([0.0, 1.0], 1.0),
    ([1.0, 0.0], 1.0),
    ([1.0, 1.0], 0.0),
];

/// How to evolve. Change these to see what they do.
///
/// - `seed`: where the random choices start. Runs are alike, but not the same: some of
///   the work goes on side by side, and does not always end in the same order.
/// - `populationSize`: creatures in a generation. With more, a run gets there more
///   surely, and each generation takes longer.
/// - `targetError`: stop once the mean squared error is this small.
/// - `iterations` and `timeoutMinutes`: stop after this many generations or minutes,
///   even without the target.
/// - `discoverySampleRate`: -1 turns off Discovery, a search on the graphics card for
///   better structure. The `discovery/` example shows it.
const OPTIONS: &str = r#"{
    "seed": 42,
    "populationSize": 100,
    "targetError": 0.02,
    "iterations": 1000,
    "timeoutMinutes": 2,
    "discoverySampleRate": -1
}"#;

const CHAMPION: &str = ".getting-started/champion.json";

fn main() -> Result<(), Box<dyn Error>> {
    println!("🧠 Hello NEAT: evolving a network that learns XOR\n");
    let correct = hello(OPTIONS, Path::new(CHAMPION))?;
    if correct < XOR.len() {
        println!(
            "\nEvolution stopped before every answer was right. Run it again, or raise \
             `iterations` in OPTIONS."
        );
    }
    Ok(())
}

/// Steps 2 to 5. Gives the number of right answers.
fn hello(options: &str, file: &Path) -> Result<usize, Box<dyn Error>> {
    // Step 2: two inputs, one output, random weights. No hidden neurons yet.
    let numbers = Numbers::new(Some(42));
    let first = Creature::new(2, 1, &mut || numbers.next())?;

    // Step 3: evolve. The champion is the best creature of all generations.
    let records = XOR.map(|(inputs, answer)| TrainingRecord {
        inputs: inputs.to_vec(),
        outputs: vec![answer],
    });
    let setup = Setup::new(options.parse()?, Judge::Records(records.to_vec()));
    let ended = evolve(setup, first.clone(), Vec::new(), |_| ())?;
    let outcome = ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    println!("Generations:  {}", outcome.generation);
    println!(
        "Error:        {:.4} (0 is perfect)",
        mean_squared_error(&champion)?
    );
    println!("At the start: {}", size(&first));
    println!("Now:          {}", size(&champion));

    // Step 4: use it.
    println!("\nWhat the champion answers:");
    let mut correct = 0;
    for (inputs, answer) in XOR {
        let given = champion.activate(&inputs)?[0];
        let rounded = if given >= 0.5 { 1.0 } else { 0.0 };
        correct += usize::from(rounded == answer);
        let [a, b] = inputs;
        println!("  {a} XOR {b} = {answer}   it says {given:.3} → {rounded}");
    }
    println!("\n{correct} of {} answers are right.", XOR.len());

    // Step 5: save it, and load it again.
    if let Some(folder) = file.parent() {
        fs::create_dir_all(folder)?;
    }
    fs::write(file, champion.to_json()?)?;
    let loaded = Creature::from_json(&fs::read_to_string(file)?)?;
    println!("\nThe champion is saved in {}.", file.display());
    let given = loaded.activate(&[0.0, 1.0])?[0];
    println!("Loaded again, it says {given:.3} to 0 XOR 1.");
    Ok(correct)
}

/// How far the answers are from the right ones. This is what evolution makes small.
fn mean_squared_error(creature: &Creature) -> Result<f32, Box<dyn Error>> {
    let mut total = 0.0;
    for (inputs, answer) in XOR {
        total += (creature.activate(&inputs)?[0] - answer).powi(2);
    }
    Ok(total / 4.0)
}

fn size(creature: &Creature) -> String {
    let structure = creature.structure();
    format!(
        "{} hidden neurons, {} synapses",
        structure.neurons.len() - structure.output,
        structure.synapses.len()
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use neat_ai_examples::seeds::seeds;

    /// Runs the example with a file of its own.
    fn learn(options: &str, name: &str) -> (usize, Creature) {
        let folder = std::env::temp_dir().join(format!("{name}-{}", std::process::id()));
        let file = folder.join("champion.json");
        let correct = hello(options, &file).expect("a champion");
        let saved = fs::read_to_string(&file).expect("a file");
        fs::remove_dir_all(folder).expect("the folder goes");
        (correct, Creature::from_json(&saved).expect("a creature"))
    }

    #[test]
    fn it_learns_xor() {
        // One that gets stuck gives way to the next seed.
        let options = OPTIONS.replace("1000", "300");
        let mut runs = seeds(&options).map(|options| learn(&options, "hello-neat"));
        let good = |run: &(usize, Creature)| mean_squared_error(&run.1).unwrap() <= 0.02;
        let (correct, _) = runs.find(good).expect("a run that learns it");
        assert_eq!(correct, 4);
    }

    #[test]
    fn a_run_that_ends_early_still_has_a_champion() {
        let short = OPTIONS.replace("1000", "1").replace("0.02", "0");
        let (_, champion) = learn(&short, "hello-neat-short");
        assert!(mean_squared_error(&champion).unwrap().is_finite());
    }
}
