//! # Intelligent design: evolve a network, then look for better squashes
//!
//! A "squash" is the function that a neuron puts its sum through, such as TANH or GELU.
//! Evolution changes squashes too, but by chance. Intelligent design does it on purpose:
//! it takes a finished network, tries another squash on one hidden neuron after the
//! other, and keeps what raises the score.
//!
//! 1. **Write the data.** A network made by hand, the teacher, answers 500 random
//!    questions. Evolution sees the questions and the answers, never the teacher.
//! 2. **Evolve** a creature that answers as the teacher does.
//! 3. **Scan** the champion: does any hidden neuron do better with the squash that you
//!    name? Where one does, try a few others on it too.
//! 4. **Combine** what the scan found in one network, and save it.
//!
//! Run it with `cargo run --release --example intelligent_design`, or name the squash to
//! try: `cargo run --release --example intelligent_design -- Swish`.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::{Duration, Instant};

use neat_ai::design::{Design, Found, Scan};
use neat_ai::discovery::scoring::{Score, Scorer};
use neat_ai::discovery::search::Control;
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::Creature;
use neat_ai::random::Numbers;
use neat_ai_examples::run_chart::{RunChart, Size};
use neat_ai_examples::training_data;
use rust_scorer::cost::CostKind;

/// How to evolve. `getting_started` and `ockham_pruning` explain the other options.
///
/// `mutationRate` is the share of new creatures that get a random change, and
/// `mutationAmount` is how many changes each of those gets. With `costOfGrowth` at 0,
/// only the error counts, so a larger network is as good as a small one.
const OPTIONS: &str = r#"{
    "seed": 8,
    "populationSize": 60,
    "trainPerGen": 0,
    "costOfGrowth": 0,
    "mutationRate": 0.8,
    "mutationAmount": 5,
    "targetError": 0.0001,
    "iterations": 20000,
    "timeoutMinutes": 1,
    "discoverySampleRate": -1
}"#;

/// The same stop conditions, for the chart.
const TARGET_ERROR: f64 = 0.0001;
const TIMEOUT_MINUTES: u64 = 1;

/// What to try next on a neuron that does better with the squash that you name.
const ALTERNATIVES: [&str; 8] = [
    "GELU",
    "Swish",
    "LeakyReLU",
    "Mish",
    "SELU",
    "ELU",
    "TANH",
    "LOGISTIC",
];

/// What the scan takes off the score for a hidden neuron. A synapse takes a tenth.
const COST_OF_GROWTH: f64 = 1e-7;

fn main() -> Result<(), Box<dyn Error>> {
    let target = std::env::args().nth(1).unwrap_or_else(|| "GELU".into());
    println!("🧬 Intelligent design: evolve a network, then try {target} in it\n");
    let folder = Path::new(".intelligent-design");
    let found = evolve_and_improve(OPTIONS, &target, folder)?;
    let (chart, tried, [was, now]) = (&found.chart, &found.tried, &found.squashes);
    println!("The champion");
    println!("  Generations:    {}", chart.generations);
    println!("  Hidden neurons: {}", was.len());
    println!("  Their squashes: {}", was.join(", "));
    println!("\nThe scan tried {} changes.", tried.tested);
    for line in &found.better {
        println!("  {line}");
    }
    println!("\nAll together: {}", found.message.trim_end());
    println!("Squashes now: {}", now.join(", "));
    println!("\nScore before: {:.9}", found.before.score);
    println!("Score after:  {:.9}", found.after.score);
    println!("Error before: {:.9}", found.before.error);
    println!("Error after:  {:.9}", found.after.error);
    println!("\nThe champion, the improved network and a chart are in");
    println!("{}.", folder.display());
    Ok(())
}

/// A champion before and after the scan.
struct Improved {
    chart: RunChart<'static>,
    /// The squash of each hidden neuron, before the scan and after.
    squashes: [Vec<String>; 2],
    before: Score,
    after: Score,
    tried: Found,
    /// The neurons that do better alone, one to a line.
    better: Vec<String>,
    /// How NEAT-AI says what it combined.
    message: String,
}

fn evolve_and_improve(
    options: &str,
    target: &str,
    folder: &Path,
) -> Result<Improved, Box<dyn Error>> {
    // Step 1: the data.
    let data = folder.join("data");
    let file = data.join("training.bin");
    training_data::write(&teacher()?, 500, 42_424_242, &file)?;

    // Step 2: evolve, starting with no hidden neurons, and save the champion.
    let numbers = Numbers::new(Some(8));
    let first = Creature::new(4, 1, &mut || numbers.next())?;
    let setup = Setup::new(options.parse()?, Judge::Data(data));
    let start = Instant::now();
    let ended = evolve(setup, first.clone(), Vec::new(), |_| ())?;
    let outcome = ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    fs::write(folder.join("champion.json"), champion.to_json()?)?;
    let chart = RunChart {
        title: "Intelligent Design: one run",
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

    // Step 3: scan. Every candidate is scored on all the data.
    let scorer = Scorer {
        files: vec![file],
        cost: CostKind::Mse,
        output_weights: None,
        feedback_loop: false,
    };
    let control = Control::default();
    let design = |best_score| Design {
        evaluator: &scorer,
        control: &control,
        cost_of_growth: COST_OF_GROWTH,
        best_score,
    };
    let (_, before) = design(0.0).change(&champion, [])?;
    let design = design(before.score);
    // Each candidate that does better goes here. Nothing of an old run may stay.
    let output = folder.join("output");
    if output.exists() {
        fs::remove_dir_all(&output)?;
    }
    fs::create_dir_all(&output)?;
    let scan = Scan {
        creature: Creature::clone(&champion),
        target: target.into(),
        alternatives: ALTERNATIVES.map(String::from).into(),
        folder: output,
        epsilon: 1e-8,
        most: 5,
        threads: 1,
        time: Duration::from_secs(60),
        seed: Some(1),
    };
    let tried = scan.run(&design)?;
    let neurons = &champion.structure().neurons;
    let better = tried.improvements.iter().map(|better| {
        let neuron = neurons.iter().find(|neuron| neuron.uuid == better.uuid);
        let was = neuron.and_then(|neuron| neuron.squash.as_deref());
        let (name, was) = (&better.uuid[..8], was.unwrap_or("none"));
        format!(
            "Neuron {name}: {was} → {}, score {:.9}",
            better.squash, better.score
        )
    });
    let better = better.collect();

    // Step 4: combine. Changes that help alone may not help together: then the best
    // one stands.
    let (combined, message) = design.combine(&champion, &tried.improvements)?;
    let network = combined.unwrap_or_else(|| Creature::clone(&champion));
    let (_, after) = design.change(&network, [])?;
    fs::write(folder.join("improved.json"), network.to_json()?)?;
    Ok(Improved {
        chart,
        squashes: [&champion, &network].map(hidden_squashes),
        before,
        after,
        tried,
        better,
        message,
    })
}

fn hidden_squashes(creature: &Creature) -> Vec<String> {
    let neurons = creature.structure().neurons.iter();
    let hidden = neurons.filter(|neuron| neuron.neuron_type == "hidden");
    hidden.filter_map(|neuron| neuron.squash.clone()).collect()
}

/// The network that makes the data: five hidden neurons, each with another squash.
fn teacher() -> Result<Creature, Box<dyn Error>> {
    const NEURONS: [(&str, &str, f64); 6] = [
        ("hidden-0", "TANH", 0.1),
        ("hidden-1", "LOGISTIC", -0.2),
        ("hidden-2", "LeakyReLU", 0.05),
        ("hidden-3", "SELU", -0.1),
        ("hidden-4", "Swish", 0.15),
        ("output-0", "LOGISTIC", 0.0),
    ];
    const SYNAPSES: [(&str, &str, f64); 18] = [
        ("input-0", "hidden-0", 0.5),
        ("input-1", "hidden-0", -0.3),
        ("input-1", "hidden-1", 0.7),
        ("input-2", "hidden-1", 0.4),
        ("input-2", "hidden-2", -0.2),
        ("input-3", "hidden-2", 0.6),
        ("input-0", "hidden-3", 0.3),
        ("input-3", "hidden-3", -0.4),
        ("input-1", "hidden-4", 0.5),
        ("input-2", "hidden-4", 0.2),
        ("hidden-0", "hidden-2", 0.3),
        ("hidden-1", "hidden-3", -0.2),
        ("hidden-2", "hidden-4", 0.4),
        ("hidden-0", "output-0", 0.6),
        ("hidden-1", "output-0", -0.3),
        ("hidden-2", "output-0", 0.4),
        ("hidden-3", "output-0", -0.5),
        ("hidden-4", "output-0", 0.7),
    ];
    let neurons = NEURONS.map(|(uuid, squash, bias)| {
        let kind = uuid.split('-').next().unwrap_or_default();
        format!(r#"{{"type":"{kind}","uuid":"{uuid}","squash":"{squash}","bias":{bias}}}"#)
    });
    let synapses = SYNAPSES.map(|(from, to, weight)| {
        format!(r#"{{"fromUUID":"{from}","toUUID":"{to}","weight":{weight}}}"#)
    });
    let json = format!(
        r#"{{"input":4,"output":1,"neurons":[{}],"synapses":[{}]}}"#,
        neurons.join(","),
        synapses.join(",")
    );
    Ok(Creature::from_json(&json)?)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(name: &str, options: &str, target: &str) -> Result<Improved, Box<dyn Error>> {
        let folder = format!("intelligent-design-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        let found = evolve_and_improve(options, target, &folder);
        fs::remove_dir_all(folder).expect("the folder goes");
        found
    }

    #[test]
    fn evolution_reaches_the_target_and_the_scan_goes_further() {
        let found = run("all", OPTIONS, "GELU").expect("an improved network");
        assert!(found.before.error <= TARGET_ERROR, "{}", found.before.error);
        assert!(found.after.error < found.before.error);
        assert!(found.after.score > found.before.score);
        let [was, now] = found.squashes;
        assert_eq!(now.len(), was.len());
        assert_ne!(now, was);
    }

    #[test]
    fn a_champion_with_no_hidden_neurons_stays_as_it_is() {
        // Any creature is good enough here, so the first one wins at once.
        let options = OPTIONS.replace("0.0001", "1");
        let found = run("one", &options, "GELU").expect("the same network");
        assert!(found.squashes.concat().is_empty());
        assert_eq!(found.tried.tested, 0);
        assert_eq!(found.after.error, found.before.error);
    }

    #[test]
    fn a_squash_that_does_not_exist_is_refused() {
        let options = OPTIONS.replace("20000", "1");
        let refused = run("name", &options, "GELUU").err().expect("a refusal");
        assert!(refused.to_string().contains("GELUU"), "{refused}");
    }

    #[test]
    fn the_teacher_has_five_hidden_neurons_and_answers_differ() {
        let teacher = teacher().expect("a creature");
        let squashes = hidden_squashes(&teacher);
        assert_eq!(squashes, ["TANH", "LOGISTIC", "LeakyReLU", "SELU", "Swish"]);
        assert_eq!(Size::of(&teacher).synapses, 18);
        let low = teacher.activate(&[-1.0; 4]).expect("an answer");
        let high = teacher.activate(&[1.0; 4]).expect("an answer");
        assert_ne!(low, high);
    }

    #[test]
    fn the_chart_names_the_real_stop_conditions() {
        assert!(OPTIONS.contains(&format!("\"targetError\": {TARGET_ERROR},")));
        assert!(OPTIONS.contains(&format!("\"timeoutMinutes\": {TIMEOUT_MINUTES},")));
    }
}
