//! # CRISPR injection: give evolution what you know
//!
//! Evolution finds the structure of a network by luck. Sometimes you know a part of it
//! already. CRISPR is a way to edit the genes of living things. In NEAT-AI it is a way to
//! put a few neurons and synapses that you designed, a piece of DNA, into a run.
//!
//! 1. **Make the data.** A network made by hand, the teacher, answers 256 random
//!    questions.
//! 2. **Read the DNA.** There are two pieces. One is a good idea about the teacher, and
//!    the other one is a wrong idea.
//! 3. **Evolve** with no DNA, with the wrong idea and with the good one, ten times each,
//!    and compare.
//! 4. **Evolve once more**, with both pieces, for as long as it takes to make almost no
//!    error. Save the champion and two charts.
//!
//! Run it with `cargo run --release --example crispr_injection`.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Instant;

use neat_ai::evolve::events::{Happening, Note};
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::Creature;
use neat_ai_examples::line_chart::{Line, LineChart};
use neat_ai_examples::run_chart::{RunChart, Size};
use neat_ai_examples::{by_hand, training_data};

/// The good idea: what matters is which of the two inputs is larger.
///
/// These are two neurons that compare the inputs, one each way round. At first they
/// cancel each other out, so a network that gets them answers as it did before.
const COMPARE: &str = include_str!("compare.json");

/// The wrong idea: the answer goes up and down in waves as the first input grows.
const WAVE: &str = include_str!("wave.json");

/// How many runs there are of each kind. Luck decides a single one.
const RUNS: u32 = 10;

/// How to evolve when comparing. `getting_started` and `intelligent_design` explain these
/// options.
const COMPARING: &str = r#"{
    "populationSize": 30,
    "costOfGrowth": 0,
    "mutationRate": 0.6,
    "mutationAmount": 3,
    "trainPerGen": 0,
    "targetError": 0.001,
    "iterations": 300,
    "timeoutMinutes": 5,
    "discoverySampleRate": -1
}"#;

/// How to evolve at the end. The mutations are smaller, and NEAT-AI trains some of the
/// networks as well. Both take the error down further.
const TO_THE_END: &str = r#"{
    "populationSize": 30,
    "costOfGrowth": 0,
    "mutationRate": 0.3,
    "mutationAmount": 1,
    "targetError": 0.00001,
    "iterations": 20000,
    "timeoutMinutes": 5,
    "discoverySampleRate": -1
}"#;

/// Its stop conditions, for the chart.
const TARGET_ERROR: f64 = 0.000_01;
const TIMEOUT_MINUTES: u64 = 5;

/// What came of a run.
struct Run {
    first: Creature,
    champion: Creature,
    generations: u32,
    error: f64,
    score: f64,
    /// The generations with a better network than before, and the error of that one.
    steps: Vec<(usize, f64)>,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("🧬 CRISPR injection: give evolution what you know\n");
    let folder = Path::new(".crispr-injection");
    let data = folder.join("data");

    // Step 1.
    training_data::write(&teacher()?, 256, 88_008_800, &data.join("training.bin"))?;

    // Steps 2 and 3.
    println!("{RUNS} runs of each kind, of 300 generations at most:\n");
    println!("               Error down to 0.001   Mean generations   Mean error");
    let kinds: [(&str, &str, &[&str]); 3] = [
        ("no DNA", "#7f7f7f", &[]),
        ("a wrong idea", "#d62728", &[WAVE]),
        ("a good idea", "#1f77b4", &[COMPARE]),
    ];
    let mut firsts = Vec::new();
    for (name, colour, dna) in kinds {
        let runs = (1..=RUNS).map(|seed| run(COMPARING, seed, dna, &data));
        let mut runs = runs.collect::<Result<Vec<_>, _>>()?;
        let done = runs.iter().filter(|run| run.error <= 0.001).count();
        let mean = |of: fn(&Run) -> f64| runs.iter().map(of).sum::<f64>() / runs.len() as f64;
        let generations = mean(|run| f64::from(run.generations));
        let error = mean(|run| run.error);
        println!("{name:<13}  {done:>10} of {RUNS}   {generations:>16.0}   {error:>10.4}");
        firsts.push((name, colour, runs.swap_remove(0)));
    }
    let lines = firsts.iter().map(|(name, colour, run)| Line {
        name,
        colour,
        points: &run.steps,
    });
    let chart = LineChart {
        title: "Evolving with and without DNA",
        across: "generations",
        up: "error of the best network",
        lines: &lines.collect::<Vec<_>>(),
    };
    fs::write(folder.join("with_and_without.svg"), chart.svg()?)?;

    // Step 4.
    println!("\nEvolving with both ideas until almost no error is left...");
    let start = Instant::now();
    let run = run(TO_THE_END, 1, &[WAVE, COMPARE], &data)?;
    let time = start.elapsed();
    println!("  Generations:  {}", run.generations);
    println!("  Error:        {:.7}", run.error);
    println!(
        "  The champion has {} neurons from the good idea and {} from the wrong one",
        from(&run.champion, "compare"),
        from(&run.champion, "wave")
    );
    fs::write(folder.join("champion.json"), run.champion.to_json()?)?;
    let chart = RunChart {
        title: "CRISPR Injection: one run",
        error: run.error,
        score: run.score,
        generations: run.generations,
        time,
        first: Size::of(&run.first),
        champion: Size::of(&run.champion),
        target_error: TARGET_ERROR,
        timeout_minutes: TIMEOUT_MINUTES,
    };
    fs::write(folder.join("evolution_summary.svg"), chart.svg()?)?;
    println!("\nThe network and the charts are in {}.", folder.display());
    Ok(())
}

/// Evolves a network for `data`. In each generation NEAT-AI puts one piece of the `dna`
/// into a copy of its best network, and that copy has to prove itself like any other.
fn run(options: &str, seed: u32, dna: &[&str], data: &Path) -> Result<Run, Box<dyn Error>> {
    // The answers are from 0 to 1. With this cost the first network's are as well.
    let first = training_data::first_network(data, 2, 1, "BINARY_CROSS_ENTROPY", seed)?;
    let options = options.replacen('{', &format!("{{ \"seed\": {seed},"), 1);
    let mut setup = Setup::new(options.parse()?, Judge::Data(data.into()));
    for piece in dna {
        setup.dna.push(piece.parse()?);
    }
    let mut steps: Vec<(usize, f64)> = Vec::new();
    let ended = evolve(setup, first.clone(), Vec::new(), |note| {
        if let Note::Event(event) = note
            && let Happening::GenerationComplete(now) = event.what
        {
            // Nothing is taken off the score for the size here, so the rest is the error.
            let error = 1.0 - now.best_fitness;
            if steps.last().is_none_or(|&(_, best)| error < best) {
                steps.push((now.generation as usize, error));
            }
        }
    })?;
    let outcome = ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    Ok(Run {
        first,
        champion: Creature::clone(&champion),
        generations: outcome.generation,
        error: outcome.error,
        score: outcome.score,
        steps,
    })
}

/// How many of the neurons of `creature` came from the piece of DNA called `id`. NEAT-AI
/// tags what it puts in.
fn from(creature: &Creature, id: &str) -> usize {
    let neurons = creature.structure().neurons.iter();
    let tags = neurons.filter_map(|neuron| creature.neuron_tags(&neuron.uuid));
    tags.filter(|tags| tags.get("CRISPR") == Some(id)).count()
}

/// The network that makes the data. Both of its hidden neurons compare the two inputs.
fn teacher() -> Result<Creature, Box<dyn Error>> {
    let neurons = [
        ("hidden-0", "TANH", 0.5),
        ("hidden-1", "TANH", -0.5),
        ("output-0", "LOGISTIC", 0.0),
    ];
    let synapses = [
        ("input-0", "hidden-0", 4.0),
        ("input-1", "hidden-0", -3.5),
        ("input-0", "hidden-1", -3.0),
        ("input-1", "hidden-1", 3.5),
        ("hidden-0", "output-0", 5.0),
        ("hidden-1", "output-0", 5.0),
    ];
    by_hand::network(2, &neurons, &synapses)
}

#[cfg(test)]
mod tests {
    use super::*;
    use neat_ai::crispr::{Dna, apply};

    fn data(name: &str) -> std::path::PathBuf {
        let folder = format!("crispr-injection-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        let teacher = teacher().expect("a creature");
        let file = folder.join("training.bin");
        training_data::write(&teacher, 256, 88_008_800, &file).expect("a file");
        folder
    }

    #[test]
    fn a_good_idea_helps() {
        let data = data("compare");
        let evolve = |seed, dna: &[&str]| run(COMPARING, seed, dna, &data).expect("a champion");
        // Now and then a run gets stuck, with the idea too. Three of ten have to do well.
        let pairs = (1..=10).map(|seed| [evolve(seed, &[]), evolve(seed, &[COMPARE])]);
        let helped = pairs.filter(|[without, with]| {
            let is_quicker = with.generations < without.generations;
            with.error <= 0.001 && with.error < without.error && is_quicker
        });
        let helped: Vec<_> = helped.take(3).collect();
        assert_eq!(helped.len(), 3);
        for [without, with] in helped {
            assert_eq!(from(&without.champion, "compare"), 0);
            assert!(from(&with.champion, "compare") > 0);
            for run in [without, with] {
                let &(_, last) = run.steps.last().expect("a step");
                assert!((last - run.error).abs() < 1e-5, "{last} {}", run.error);
            }
        }
        fs::remove_dir_all(data).expect("the folder goes");
    }

    #[test]
    fn the_last_run_gets_by_with_a_wrong_idea() {
        let data = data("both");
        // The full run takes too long here. This one stops early, and one that gets stuck
        // gives way to the next seed.
        let options = TO_THE_END
            .replace("0.00001", "0.0001")
            .replace("20000", "300");
        let mut runs =
            (1..=10).map(|seed| run(&options, seed, &[WAVE, COMPARE], &data).expect("a champion"));
        let run = runs
            .find(|run| run.error <= 0.0001)
            .expect("a run that reaches the target");
        fs::remove_dir_all(data).expect("the folder goes");
        assert!(from(&run.champion, "compare") > 0);
    }

    #[test]
    fn the_good_idea_changes_no_answer_at_first() {
        let data = data("answers");
        let cost = "BINARY_CROSS_ENTROPY";
        let host = training_data::first_network(&data, 2, 1, cost, 1).expect("a creature");
        fs::remove_dir_all(data).expect("the folder goes");
        let with = |dna: &str| {
            let dna = Dna::read(&dna.parse().expect("JSON")).expect("DNA");
            let edited = apply(&host, None, &dna, &mut || unreachable!());
            edited.expect("it fits").expect("it is new").creature
        };
        let (compare, wave) = (with(COMPARE), with(WAVE));
        let answer =
            |creature: &Creature, inputs: &[f32]| creature.activate(inputs).expect("an answer")[0];
        for inputs in [[0.3, -0.8], [-0.5, -0.1], [0.9, 0.4]] {
            let before = answer(&host, &inputs);
            assert!((answer(&compare, &inputs) - before).abs() < 1e-6);
            assert!((answer(&wave, &inputs) - before).abs() > 0.01);
        }
        assert_eq!((from(&compare, "compare"), from(&compare, "wave")), (2, 0));
    }

    #[test]
    fn the_chart_names_the_real_stop_conditions() {
        assert!(TO_THE_END.contains(&format!("\"targetError\": {TARGET_ERROR:.5},")));
        assert!(TO_THE_END.contains(&format!("\"timeoutMinutes\": {TIMEOUT_MINUTES},")));
    }
}
