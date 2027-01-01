//! # Evolution showcase: a long run, from a first network that suits the data
//!
//! Most examples start from a network with no hidden neurons and stop after a few
//! hundred generations. This one starts better and runs for thousands, and shows how the
//! score rises and the networks grow on the way.
//!
//! 1. **Write the data.** A network made by hand, the teacher, answers 96 random
//!    questions. Evolution sees the questions and the answers, never the teacher.
//! 2. **Make a first network for that data.** `Creature::for_dataset` looks at the
//!    records. It decides how many hidden neurons to start with, which squashes suit
//!    them, and how large the random weights should be.
//! 3. **Evolve**, and tell after 1, 10, 100 and 1,000 generations how it goes.
//! 4. **Save** the champion and a chart of the run.
//!
//! Run it with `cargo run --release --example evolution_showcase`.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Instant;

use neat_ai::evolve::events::{Generation, Happening, Note};
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::training_data::read_dir;
use neat_ai::neat_core::{Creature, ProblemHints, TrainingDataConfig};
use neat_ai::random::Numbers;
use neat_ai_examples::run_chart::{RunChart, Size};
use neat_ai_examples::{by_hand, training_data};

/// How to evolve. `getting_started` and `intelligent_design` explain these options.
const OPTIONS: &str = r#"{
    "seed": 3,
    "populationSize": 12,
    "trainPerGen": 0,
    "costOfGrowth": 0,
    "mutationRate": 0.6,
    "mutationAmount": 3,
    "targetError": 0.05,
    "iterations": 20000,
    "timeoutMinutes": 5,
    "discoverySampleRate": -1
}"#;

/// The same stop conditions, for the chart.
const TARGET_ERROR: f64 = 0.05;
const TIMEOUT_MINUTES: u64 = 5;

fn main() -> Result<(), Box<dyn Error>> {
    println!("🧬 Evolution showcase: this takes up to {TIMEOUT_MINUTES} minutes\n");
    println!("Generation  Best score  Mean neurons  Mean synapses");
    let folder = Path::new(".evolution-showcase");
    let chart = showcase(OPTIONS, folder, |now| {
        let (generation, best) = (now.generation, now.best_fitness);
        let (neurons, synapses) = (now.average_neurons, now.average_synapses);
        println!("{generation:>10}  {best:>10.4}  {neurons:>12.1}  {synapses:>13.1}");
    })?;
    let size = |size: Size| format!("{} neurons, {} synapses", size.neurons, size.synapses);
    println!("\nGenerations:  {}", chart.generations);
    println!("Error:        {:.4}", chart.error);
    println!("At the start: {}", size(chart.first));
    println!("The champion: {}", size(chart.champion));
    if chart.error > TARGET_ERROR {
        println!("\nThe time was up before the error was down to {TARGET_ERROR}.");
    }
    println!("\nThe teacher, the champion and a chart are in");
    println!("{}.", folder.display());
    Ok(())
}

/// Runs the four steps in `folder`. `tell` hears of generation 1, 10, 100 and so on.
fn showcase(
    options: &str,
    folder: &Path,
    mut tell: impl FnMut(&Generation),
) -> Result<RunChart<'static>, Box<dyn Error>> {
    // Step 1: the data.
    let data = folder.join("data");
    let teacher = teacher()?;
    training_data::write(&teacher, 96, 96_009_600, &data.join("training.bin"))?;
    fs::write(folder.join("teacher.json"), teacher.to_json()?)?;

    // Step 2: the first network, for that data.
    let first = first_network(&data)?;

    // Step 3: evolve. The run says what happens in it, one note after the other.
    let setup = Setup::new(options.parse()?, Judge::Data(data));
    let start = Instant::now();
    let mut next = 1;
    let ended = evolve(setup, first.clone(), Vec::new(), |note| {
        if let Note::Event(event) = note
            && let Happening::GenerationComplete(now) = event.what
            && now.generation == next
        {
            tell(&now);
            next *= 10;
        }
    })?;
    let outcome = ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;

    // Step 4: save the champion and the chart.
    fs::write(folder.join("champion.json"), champion.to_json()?)?;
    let chart = RunChart {
        title: "Evolution Showcase: one run",
        error: outcome.error,
        score: outcome.score,
        generations: outcome.generation,
        time: start.elapsed(),
        first: Size::of(&first),
        champion: Size::of(&champion),
        target_error: TARGET_ERROR,
        timeout_minutes: TIMEOUT_MINUTES,
    };
    fs::write(folder.join("evolution_summary.svg"), chart.svg()?)?;
    Ok(chart)
}

/// A network for the records in the folder `data`: random weights, in a shape that
/// suits them.
///
/// The cost is the one that evolution uses unless told otherwise, the mean squared
/// error. It makes the output a plain sum, which can be any number.
fn first_network(data: &Path) -> Result<Creature, Box<dyn Error>> {
    let records = read_dir(data, &TrainingDataConfig::new(4, 1))?;
    let hints = ProblemHints {
        cost: Some("MSE".into()),
        ..ProblemHints::default()
    };
    let numbers = Numbers::new(Some(7));
    Ok(Creature::for_dataset(&records, &hints, &mut || {
        numbers.next()
    })?)
}

/// The network that makes the data. Each hidden neuron compares two of the inputs.
fn teacher() -> Result<Creature, Box<dyn Error>> {
    let neurons = [
        ("hidden-0", "TANH", 0.4),
        ("hidden-1", "TANH", -0.3),
        ("hidden-2", "TANH", 0.2),
        ("hidden-3", "TANH", -0.1),
        ("output-0", "IDENTITY", 0.0),
    ];
    let synapses = [
        ("input-0", "hidden-0", 3.5),
        ("input-1", "hidden-0", -3.0),
        ("input-2", "hidden-1", -3.2),
        ("input-3", "hidden-1", 3.4),
        ("input-0", "hidden-2", 2.8),
        ("input-2", "hidden-2", -2.6),
        ("input-1", "hidden-3", 2.5),
        ("input-3", "hidden-3", -2.7),
        ("hidden-0", "output-0", 1.5),
        ("hidden-1", "output-0", -1.4),
        ("hidden-2", "output-0", 1.2),
        ("hidden-3", "output-0", -1.1),
    ];
    by_hand::network(4, &neurons, &synapses)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let folder = format!("evolution-showcase-{name}-{}", std::process::id());
        std::env::temp_dir().join(folder)
    }

    #[test]
    fn the_score_rises_as_the_networks_grow() {
        // The full run takes too long here. This one stops early.
        let options = OPTIONS.replace("0.05", "0.3");
        let folder = temp("run");
        let mut told = Vec::new();
        let chart = showcase(&options, &folder, |now| {
            told.push((now.generation, now.best_fitness));
        })
        .expect("a champion");
        let champion = fs::read_to_string(folder.join("champion.json")).expect("a file");
        let champion = Creature::from_json(&champion).expect("a creature");
        assert!(folder.join("evolution_summary.svg").exists());
        fs::remove_dir_all(folder).expect("the folder goes");

        assert!(chart.error <= 0.3, "{}", chart.error);
        assert_eq!(chart.champion, Size::of(&champion));
        assert!(chart.champion.neurons > chart.first.neurons);
        assert!(chart.champion.synapses > chart.first.synapses);
        let generations: Vec<u32> = told.iter().map(|&(generation, _)| generation).collect();
        assert_eq!(generations, [1, 10, 100]);
        assert!(told.is_sorted_by(|(_, before), (_, after)| before < after));
    }

    #[test]
    fn the_first_network_suits_the_data() {
        let data = temp("first");
        let teacher = teacher().expect("a creature");
        training_data::write(&teacher, 96, 1, &data.join("training.bin")).expect("a file");
        let first = first_network(&data).expect("a creature");
        fs::remove_dir_all(data).expect("the folder goes");
        let neurons = &first.structure().neurons;
        let (output, hidden) = neurons.split_last().expect("neurons");
        assert_eq!(hidden.len(), 4);
        assert_eq!(output.squash.as_deref(), Some("IDENTITY"));
    }

    #[test]
    fn no_records_make_no_first_network() {
        let data = temp("none");
        fs::create_dir_all(&data).expect("a folder");
        let refused = first_network(&data);
        fs::remove_dir_all(data).expect("the folder goes");
        assert!(refused.is_err());
    }

    #[test]
    fn the_teachers_answers_differ() {
        let teacher = teacher().expect("a creature");
        let low = teacher
            .activate(&[-1.0, 1.0, 1.0, -1.0])
            .expect("an answer");
        let high = teacher
            .activate(&[1.0, -1.0, -1.0, 1.0])
            .expect("an answer");
        assert!(high[0] - low[0] > 1.0, "{low:?} {high:?}");
    }

    #[test]
    fn the_chart_names_the_real_stop_conditions() {
        assert!(OPTIONS.contains(&format!("\"targetError\": {TARGET_ERROR},")));
        assert!(OPTIONS.contains(&format!("\"timeoutMinutes\": {TIMEOUT_MINUTES},")));
    }
}
