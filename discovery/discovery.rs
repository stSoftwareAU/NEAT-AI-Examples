//! # Discovery: find a network's structure from its answers
//!
//! How many neurons does a problem need, and what should be connected to what? Nobody
//! tells NEAT-AI. This example makes a network with four hidden neurons, keeps it secret,
//! and lets evolution find a structure of its own that gives the same answers.
//!
//! 1. **Write the data.** A network made by hand, the teacher, answers 256 random
//!    questions. Evolution sees the questions and the answers, never the teacher.
//! 2. **Evolve** from a network with no hidden neurons. That is too simple for this data,
//!    so evolution has to add neurons and synapses.
//! 3. **Compare** the structure that it found with the teacher's.
//! 4. **Save** both networks and a chart of the run.
//!
//! Run it with `cargo run --release --example discovery`.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Instant;

use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::Creature;
use neat_ai::random::Numbers;
use neat_ai_examples::run_chart::{RunChart, Size};
use neat_ai_examples::{by_hand, training_data};

/// How to evolve. `getting_started` explains most of these options.
///
/// - `mutationRate` and `mutationAmount` make it change a lot, so that it tries many
///   structures.
/// - `costOfGrowth` is what each neuron and synapse takes off the score. It is very
///   little, because the errors here are very small too, but enough to keep out what
///   does not help.
const OPTIONS: &str = r#"{
    "seed": 4,
    "populationSize": 24,
    "trainPerGen": 0,
    "costOfGrowth": 0.00000003,
    "mutationRate": 0.6,
    "mutationAmount": 3,
    "targetError": 0.00001,
    "iterations": 30000,
    "timeoutMinutes": 5,
    "discoverySampleRate": -1
}"#;

/// The same stop conditions, for the chart.
const TARGET_ERROR: f64 = 0.00001;
const TIMEOUT_MINUTES: u64 = 5;

fn main() -> Result<(), Box<dyn Error>> {
    println!("🔍 Discovery: find a network's structure from its answers\n");
    let folder = Path::new(".discovery");
    let found = discover(OPTIONS, folder)?;
    let chart = &found.chart;
    println!("Generations: {}", chart.generations);
    println!("Error:       {:.7}\n", chart.error);
    describe("The start", &found.first);
    describe("The champion", &found.champion);
    describe("The teacher", &found.teacher);
    if chart.error > TARGET_ERROR {
        println!("The time was up before the error was down to {TARGET_ERROR}.\n");
    }
    println!(
        "The teacher, the champion and a chart are in {}.",
        folder.display()
    );
    Ok(())
}

/// What a run came to.
struct Found {
    teacher: Creature,
    first: Creature,
    champion: Creature,
    chart: RunChart<'static>,
}

/// Runs the steps in `folder`.
fn discover(options: &str, folder: &Path) -> Result<Found, Box<dyn Error>> {
    // Step 1: the data.
    let data = folder.join("data");
    let teacher = teacher()?;
    training_data::write(&teacher, 256, 13_371_337, &data.join("training.bin"))?;
    fs::write(folder.join("teacher.json"), teacher.to_json()?)?;

    // Step 2: evolve, from four inputs that go straight to the output.
    let numbers = Numbers::new(Some(7));
    let first = Creature::new(4, 1, &mut || numbers.next())?;
    let setup = Setup::new(options.parse()?, Judge::Data(data));
    let start = Instant::now();
    let ended = evolve(setup, first.clone(), Vec::new(), |_| {})?;
    let time = start.elapsed();
    let outcome = ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;

    // Step 4: save the champion and the chart. `main` does step 3.
    fs::write(folder.join("champion.json"), champion.to_json()?)?;
    let chart = RunChart {
        title: "Discovery: one run",
        error: outcome.error,
        score: outcome.score,
        generations: outcome.generation,
        time,
        first: Size::of(&first),
        champion: Size::of(&champion),
        target_error: TARGET_ERROR,
        timeout_minutes: TIMEOUT_MINUTES,
    };
    fs::write(folder.join("evolution_summary.svg"), chart.svg()?)?;
    Ok(Found {
        teacher,
        first,
        champion: Creature::clone(&champion),
        chart,
    })
}

/// Prints how large a network is, and what its hidden neurons do with their sums.
fn describe(name: &str, creature: &Creature) {
    let hidden = hidden(creature);
    let squashes = if hidden.is_empty() {
        "none".into()
    } else {
        hidden.join(", ")
    };
    println!("{name}");
    println!("  Hidden neurons: {squashes}");
    println!("  Synapses:       {}\n", Size::of(creature).synapses);
}

/// The squashes of the hidden neurons, in the order in which the network works.
fn hidden(creature: &Creature) -> Vec<&str> {
    let neurons = creature.structure().neurons.iter();
    let hidden = neurons.filter(|neuron| neuron.neuron_type == "hidden");
    hidden
        .map(|neuron| neuron.squash.as_deref().unwrap_or("IDENTITY"))
        .collect()
}

/// The network that makes the data. Two of its hidden neurons also feed another one.
fn teacher() -> Result<Creature, Box<dyn Error>> {
    let neurons = [
        ("hidden-0", "TANH", 0.1),
        ("hidden-1", "LeakyReLU", -0.2),
        ("hidden-2", "LOGISTIC", 0.05),
        ("hidden-3", "SELU", -0.1),
        ("output-0", "LOGISTIC", 0.0),
    ];
    let synapses = [
        ("input-0", "hidden-0", 0.5),
        ("input-1", "hidden-0", -0.3),
        ("input-1", "hidden-1", 0.7),
        ("input-2", "hidden-1", 0.4),
        ("input-2", "hidden-2", -0.2),
        ("input-3", "hidden-2", 0.6),
        ("input-0", "hidden-3", 0.3),
        ("input-3", "hidden-3", -0.4),
        ("hidden-0", "hidden-2", 0.3),
        ("hidden-1", "hidden-3", -0.2),
        ("hidden-0", "output-0", 0.6),
        ("hidden-1", "output-0", -0.4),
        ("hidden-2", "output-0", 0.5),
        ("hidden-3", "output-0", 0.3),
    ];
    by_hand::network(4, &neurons, &synapses)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn evolution_finds_hidden_neurons_that_the_data_needs() {
        // Without hidden neurons evolution comes to about 0.00018 on this data.
        let options = OPTIONS.replace("0.00001", "0.0001");
        let folder = format!("discovery-run-{}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        let found = discover(&options, &folder).expect("a champion");
        let champion = fs::read_to_string(folder.join("champion.json")).expect("a file");
        let champion = Creature::from_json(&champion).expect("a creature");
        assert!(folder.join("evolution_summary.svg").exists());
        fs::remove_dir_all(folder).expect("the folder goes");

        assert!(found.chart.error <= 0.0001, "{}", found.chart.error);
        assert!(hidden(&found.first).is_empty());
        assert!(!hidden(&found.champion).is_empty());
        assert_eq!(hidden(&champion), hidden(&found.champion));
        assert_eq!(found.chart.champion, Size::of(&champion));
    }

    #[test]
    fn the_teacher_has_four_hidden_neurons_and_answers_differ() {
        let teacher = teacher().expect("a creature");
        assert_eq!(hidden(&teacher), ["TANH", "LeakyReLU", "LOGISTIC", "SELU"]);
        let low = teacher
            .activate(&[-1.0, 1.0, 1.0, -1.0])
            .expect("an answer");
        let high = teacher
            .activate(&[1.0, -1.0, -1.0, 1.0])
            .expect("an answer");
        assert!(high[0] - low[0] > 0.2, "{low:?} {high:?}");
    }

    #[test]
    fn the_chart_names_the_real_stop_conditions() {
        assert!(OPTIONS.contains(&format!("\"targetError\": {TARGET_ERROR},")));
        assert!(OPTIONS.contains(&format!("\"timeoutMinutes\": {TIMEOUT_MINUTES},")));
    }
}
