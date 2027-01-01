//! # Crossover: a child that is better than both of its parents
//!
//! NEAT-AI makes new networks in two ways. Mutation changes one network a little.
//! Crossover takes two networks, a mother and a father, and makes a child with some
//! neurons of each. This program shows what that is good for.
//!
//! 1. **Write the data.** A network made by hand, the teacher, answers 500 random
//!    questions.
//! 2. **Breed two relatives.** Each parent has two of the teacher's four neurons right
//!    and two wrong, so both give poor answers. In each child, every neuron comes from
//!    one parent or the other. About one child in 16 has the right ones only.
//! 3. **Breed with a stranger.** The same father, but his hidden neurons have other
//!    names, as they do when two networks grow up apart. NEAT-AI pairs neurons by name,
//!    so here nothing can be mixed: every child would be a copy of a parent. Then
//!    `aligned_to` gives him the mother's names, and the good child is back.
//! 4. **Evolve** a network for the same data from random weights. This is where NEAT-AI
//!    uses crossover: most of each new generation are children of two parents.
//! 5. **Save** the networks and a chart of the run.
//!
//! Run it with `cargo run --release --example crossover`.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Instant;

use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::crossover::BreedOptions;
use neat_ai::neat_core::training_data::read_dir;
use neat_ai::neat_core::{Creature, TrainingDataConfig, TrainingRecord};
use neat_ai::random::{Numbers, uuid};
use neat_ai_examples::run_chart::{RunChart, Size};
use neat_ai_examples::{by_hand, training_data};

/// How to evolve. `getting_started` and `intelligent_design` explain these options.
const OPTIONS: &str = r#"{
    "seed": 1,
    "populationSize": 24,
    "trainPerGen": 0,
    "costOfGrowth": 0,
    "mutationRate": 0.6,
    "mutationAmount": 3,
    "targetError": 0.02,
    "iterations": 30000,
    "timeoutMinutes": 5,
    "discoverySampleRate": -1
}"#;

/// The same stop conditions, for the chart.
const TARGET_ERROR: f64 = 0.02;
const TIMEOUT_MINUTES: u64 = 5;

/// How many times a pair of parents tries for a child.
const BIRTHS: usize = 200;

fn main() -> Result<(), Box<dyn Error>> {
    println!("🔀 Crossover: a child that is better than both of its parents\n");
    let folder = Path::new(".crossover");
    let bred = breed(folder)?;
    println!("Errors (0 is perfect)");
    println!("  The mother:                       {:.4}", bred.mother);
    println!("  The father:                       {:.4}", bred.father);
    println!("  Their best child:                 {:.4}", bred.child);
    println!(
        "  {} of their {} children are better than both parents.\n",
        bred.better, bred.born
    );
    println!("The same father, but his hidden neurons have other names");
    println!("  Children:                         {}", bred.of_stranger);
    println!(
        "  The best child with names matched: {:.4}
",
        bred.matched
    );

    println!("Evolving a network from random weights...");
    let chart = learn(OPTIONS, folder)?;
    println!("  Generations:  {}", chart.generations);
    println!("  Error:        {:.4}", chart.error);
    if chart.error > TARGET_ERROR {
        println!("  The time was up before the error was down to {TARGET_ERROR}.");
    }
    println!("\nThe networks and a chart are in {}.", folder.display());
    Ok(())
}

/// The errors of the parents and of the best child of each pair.
struct Bred {
    mother: f64,
    father: f64,
    child: f64,
    /// How many children are better than both parents.
    better: usize,
    /// How many children there are.
    born: usize,
    /// How many children the mother has with the stranger.
    of_stranger: usize,
    /// The best child when the stranger has the mother's names.
    matched: f64,
}

/// Steps 1 to 3, in `folder`.
fn breed(folder: &Path) -> Result<Bred, Box<dyn Error>> {
    // Step 1: the data.
    let names = ["hidden-0", "hidden-1", "hidden-2"];
    let teacher = network(names, [true, true, true, true])?;
    let data = folder.join("data");
    training_data::write(&teacher, 500, 77_889_900, &data.join("training.bin"))?;
    let records = read_dir(&data, &TrainingDataConfig::new(3, 1))?;

    // Step 2: two relatives. What one has right, the other has wrong.
    let mother = network(names, [true, true, false, false])?;
    let father = network(names, [false, false, true, true])?;
    let brood = children(&mother, &father)?;
    let (best, child) = best(&brood, &records)?;
    let of_parents = [error(&mother, &records)?, error(&father, &records)?];
    let (born, mut better) = (brood.len(), 0);
    for child in &brood {
        let error = error(child, &records)?;
        better += usize::from(of_parents.iter().all(|&parent| error < parent));
    }

    // Step 3: a stranger.
    let strange = network(
        ["hidden-a", "hidden-b", "hidden-c"],
        [false, false, true, true],
    )?;
    let of_stranger = children(&mother, &strange)?.len();
    let brood = children(&mother, &strange.aligned_to(&mother, 0.2))?;
    let (_, matched) = self::best(&brood, &records)?;

    for (name, creature) in [
        ("teacher", &teacher),
        ("mother", &mother),
        ("father", &father),
        ("child", best),
    ] {
        fs::write(folder.join(format!("{name}.json")), creature.to_json()?)?;
    }
    let [mother, father] = of_parents;
    Ok(Bred {
        mother,
        father,
        child,
        better,
        born,
        of_stranger,
        matched,
    })
}

/// The children of `BIRTHS` tries. A child that would be a copy of a parent isn't born.
fn children(mother: &Creature, father: &Creature) -> Result<Vec<Creature>, Box<dyn Error>> {
    let numbers = Numbers::new(Some(5));
    let options = BreedOptions::default();
    let mut born = Vec::new();
    for _ in 0..BIRTHS {
        born.extend(mother.breed(father, &options, &mut || numbers.next(), &mut uuid)?);
    }
    Ok(born)
}

/// The best of `children`, and its error.
fn best<'a>(
    children: &'a [Creature],
    records: &[TrainingRecord],
) -> Result<(&'a Creature, f64), Box<dyn Error>> {
    let mut best = None;
    let mut lowest = f64::INFINITY;
    for child in children {
        let error = error(child, records)?;
        if error < lowest {
            (best, lowest) = (Some(child), error);
        }
    }
    Ok((best.ok_or("the parents have no child")?, lowest))
}

/// The mean squared error of `creature`.
fn error(creature: &Creature, records: &[TrainingRecord]) -> Result<f64, Box<dyn Error>> {
    let mut total = 0.0;
    for record in records {
        let answer = creature.activate(&record.inputs)?[0];
        total += f64::from(answer - record.outputs[0]).powi(2);
    }
    Ok(total / records.len() as f64)
}

/// Steps 4 and 5: evolves a network for the data that step 1 left in `folder`.
fn learn(options: &str, folder: &Path) -> Result<RunChart<'static>, Box<dyn Error>> {
    // The answers are from 0 to 1. This cost makes a first network whose answers are too.
    let data = folder.join("data");
    let first = training_data::first_network(&data, 3, 1, "BINARY_CROSS_ENTROPY", 7)?;
    let setup = Setup::new(options.parse()?, Judge::Data(data));
    let start = Instant::now();
    let ended = evolve(setup, first.clone(), Vec::new(), |_| {})?;
    let time = start.elapsed();
    let outcome = ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    fs::write(folder.join("champion.json"), champion.to_json()?)?;
    let chart = RunChart {
        title: "Crossover: one run",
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
    Ok(chart)
}

/// A network with three hidden neurons, which have these `names`, and an output. `right`
/// says which of the four are as the teacher has them. The others have another squash,
/// another bias and other weights.
fn network(names: [&str; 3], right: [bool; 4]) -> Result<Creature, Box<dyn Error>> {
    let [a, b, c] = names;
    let squash = |neuron: usize, yes, no| if right[neuron] { yes } else { no };
    let number = |neuron: usize, yes, no| if right[neuron] { yes } else { no };
    let neurons = [
        (a, squash(0, "TANH", "SELU"), number(0, 0.6, -0.2)),
        (b, squash(1, "LOGISTIC", "LeakyReLU"), number(1, -0.4, 0.1)),
        (c, squash(2, "TANH", "SELU"), number(2, 0.2, 0.08)),
        ("output-0", "LOGISTIC", 0.0),
    ];
    let synapses = [
        ("input-0", a, number(0, 3.0, -0.3)),
        ("input-1", a, number(0, -2.4, 0.5)),
        ("input-1", b, number(1, 3.5, -0.6)),
        ("input-2", b, number(1, 1.8, 0.4)),
        ("input-0", c, number(2, -2.5, 0.7)),
        ("input-2", c, number(2, 2.2, -0.2)),
        (a, "output-0", number(3, 3.2, -0.5)),
        (b, "output-0", number(3, -2.7, 0.6)),
        (c, "output-0", number(3, 2.8, 0.4)),
    ];
    by_hand::network(3, &neurons, &synapses)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let folder = format!("crossover-{name}-{}", std::process::id());
        std::env::temp_dir().join(folder)
    }

    #[test]
    fn a_child_has_the_best_of_both_parents() {
        let folder = temp("breed");
        let bred = breed(&folder).expect("children");
        let child = fs::read_to_string(folder.join("child.json")).expect("a file");
        let teacher = fs::read_to_string(folder.join("teacher.json")).expect("a file");
        fs::remove_dir_all(folder).expect("the folder goes");

        assert!(bred.mother > 0.1 && bred.father > 0.1);
        assert!(bred.child < 1e-9, "{}", bred.child);
        assert!((1..bred.born).contains(&bred.better), "{}", bred.better);
        // It is the teacher again, neuron for neuron.
        let question = [0.3, -0.8, 0.5];
        let answers = [child, teacher].map(|json| {
            let creature = Creature::from_json(&json).expect("a creature");
            creature.activate(&question).expect("an answer")
        });
        assert_eq!(answers[0], answers[1]);
    }

    #[test]
    fn a_stranger_needs_the_mothers_names() {
        let folder = temp("stranger");
        let bred = breed(&folder).expect("children");
        fs::remove_dir_all(folder).expect("the folder goes");
        assert_eq!(bred.of_stranger, 0);
        assert!(bred.matched < 1e-9, "{}", bred.matched);
    }

    #[test]
    fn evolution_learns_the_data() {
        let folder = temp("learn");
        breed(&folder).expect("the data");
        let chart = learn(OPTIONS, &folder).expect("a champion");
        let champion = fs::read_to_string(folder.join("champion.json")).expect("a file");
        let champion = Creature::from_json(&champion).expect("a creature");
        let records = read_dir(&folder.join("data"), &TrainingDataConfig::new(3, 1));
        let error = error(&champion, &records.expect("records")).expect("an error");
        assert!(folder.join("evolution_summary.svg").exists());
        fs::remove_dir_all(folder).expect("the folder goes");

        assert!(chart.error <= TARGET_ERROR, "{}", chart.error);
        assert!((error - chart.error).abs() < 1e-6, "{error}");
        assert_eq!(chart.champion, Size::of(&champion));
    }

    #[test]
    fn the_chart_names_the_real_stop_conditions() {
        assert!(OPTIONS.contains(&format!("\"targetError\": {TARGET_ERROR},")));
        assert!(OPTIONS.contains(&format!("\"timeoutMinutes\": {TIMEOUT_MINUTES},")));
    }
}
