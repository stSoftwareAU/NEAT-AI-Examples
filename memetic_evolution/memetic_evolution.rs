//! # Memetic evolution: remember what made a network better
//!
//! Evolution changes a network at random and keeps what helps. Most changes don't help.
//! But one that did says something: more of the same may help again. A *meme* is what you
//! learn from others in your own lifetime, in place of your genes, so a search that also
//! learns in this way is called memetic.
//!
//! 1. **Make the data.** A network made by hand, the teacher, answers 256 random
//!    questions.
//! 2. **Search with and without a memory.** Two searches look for the teacher's weights
//!    and biases. One only changes its best network at random. The other one also
//!    remembers what its best network was before the last change that helped, and lets
//!    half of the new networks go further the same way.
//! 3. **Evolve** a network for the same data with NEAT-AI, which has such a memory built
//!    in, and see what the champion owes to it.
//! 4. **Save** the champion and two charts.
//!
//! Run it with `cargo run --release --example memetic_evolution`.

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Instant;

use neat_ai::discovery::log::Log;
use neat_ai::evolve::events::Note;
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::training_data::read_dir;
use neat_ai::neat_core::{Creature, TrainingDataConfig, TrainingRecord};
use neat_ai::random::Numbers;
use neat_ai::tuning::{Scored, StepSize, Tuner};
use neat_ai_examples::line_chart::{Line, LineChart};
use neat_ai_examples::run_chart::{RunChart, Size};
use neat_ai_examples::{by_hand, training_data};

/// The course of a search: how many networks it had tried each time it found a better
/// one, and the error of that one.
type Search = Vec<(usize, f64)>;

/// How many networks a search makes from its best one before it looks which is better.
const AT_ONCE: usize = 10;

/// How many of them go further the way that helped, if the search has a memory.
const FROM_MEMORY: usize = 5;

/// A search is done when the mean squared error is at most this, or when it has tried
/// so many networks.
const GOAL: f64 = 0.001;
const MOST: usize = 20_000;

/// How many pairs of searches there are. Luck decides a single one.
const PAIRS: u32 = 20;

/// How to evolve. `getting_started` and `intelligent_design` explain these options.
const OPTIONS: &str = r#"{
    "seed": 4,
    "populationSize": 24,
    "costOfGrowth": 0,
    "mutationRate": 0.6,
    "mutationAmount": 3,
    "targetError": 0.001,
    "iterations": 3000,
    "timeoutMinutes": 5,
    "discoverySampleRate": -1
}"#;

/// The same stop conditions, for the chart.
const TARGET_ERROR: f64 = GOAL;
const TIMEOUT_MINUTES: u64 = 5;

/// How often the best network of a run became better, by what did it.
#[derive(Debug, Default)]
struct Credit {
    /// The memory: going further the way that helped.
    memory: u32,
    /// Training: working out from the errors which way each weight should go.
    training: u32,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("🧠 Memetic evolution: remember what made a network better\n");
    let folder = Path::new(".memetic-evolution");
    let data = folder.join("data");

    // Step 1: the data.
    training_data::write(&teacher()?, 256, 216_216, &data.join("training.bin"))?;

    // Step 2: the searches, and a chart of the first two.
    println!("Searching for the teacher's numbers, {PAIRS} times each way...");
    let records = read_dir(&data, &TrainingDataConfig::new(2, 1))?;
    let (mut without, mut with, mut quicker) = (0, 0, 0);
    for seed in 1..=PAIRS {
        let [forgets, remembers] = pair(seed, &records)?;
        if seed == 1 {
            fs::write(folder.join("search.svg"), chart(&forgets, &remembers)?)?;
        }
        let (forgets, remembers) = (tried(&forgets), tried(&remembers));
        without += forgets;
        with += remembers;
        quicker += u32::from(remembers < forgets);
    }
    let mean = |sum: usize| sum / PAIRS as usize;
    println!("  Without a memory: {} networks on average", mean(without));
    println!("  With a memory:    {}", mean(with));
    println!("  The memory was quicker {quicker} times\n");

    // Steps 3 and 4.
    println!("Evolving a network...");
    let (run, credit) = learn(OPTIONS, folder)?;
    println!("  Generations:  {}", run.generations);
    println!("  Error:        {:.4}", run.error);
    println!("  What made the best network better");
    println!("    The memory: {} times", credit.memory);
    println!("    Training:   {} times", credit.training);
    println!("\nThe network and the charts are in {}.", folder.display());
    Ok(())
}

/// The same search without a memory and with one.
fn pair(seed: u32, records: &[TrainingRecord]) -> Result<[Search; 2], Box<dyn Error>> {
    Ok([search(false, seed, records)?, search(true, seed, records)?])
}

/// How many networks a `search` tried in all.
fn tried(search: &Search) -> usize {
    search.last().map_or(0, |&(tried, _)| tried)
}

/// The chart of two searches.
fn chart(without: &Search, with: &Search) -> Result<String, Box<dyn Error>> {
    let lines = [
        ("without a memory", "#d62728", without),
        ("with a memory", "#1f77b4", with),
    ];
    let lines = lines.map(|(name, colour, points)| Line {
        name,
        colour,
        points,
    });
    let chart = LineChart {
        title: "Searching with and without a memory",
        across: "networks tried",
        up: "error of the best one",
        lines: &lines,
    };
    chart.svg()
}

/// Steps 3 and 4: evolves a network for the data in `folder`, and saves the champion and
/// a chart there.
fn learn(options: &str, folder: &Path) -> Result<(RunChart<'static>, Credit), Box<dyn Error>> {
    let data = folder.join("data");
    // The answers are from 0 to 1. With this cost the first network's are as well.
    let first = training_data::first_network(&data, 2, 1, "BINARY_CROSS_ENTROPY", 4)?;
    let setup = Setup::new(options.parse()?, Judge::Data(data));
    let start = Instant::now();
    let mut credit = Credit::default();
    let ended = evolve(setup, first.clone(), Vec::new(), |note| {
        // When the best network is better than the last one, NEAT-AI's log says how.
        if let Note::Line(line) = note
            && let Some((how, _)) = line.text.split_once(" increased fitness by ")
        {
            match how {
                "Fine tuning" | "Retrying" | "Backtracking" => credit.memory += 1,
                how if how.contains("Training") => credit.training += 1,
                _ => {}
            }
        }
    })?;
    let outcome = ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    fs::write(folder.join("champion.json"), champion.to_json()?)?;
    let chart = RunChart {
        title: "Memetic Evolution: one run",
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
    Ok((chart, credit))
}

/// Looks for a network that answers as the `records` do, from random numbers.
fn search(
    remembers: bool,
    seed: u32,
    records: &[TrainingRecord],
) -> Result<Search, Box<dyn Error>> {
    let numbers = Numbers::new(Some(seed));
    let mut random = || numbers.next();
    let scored = |creature: Creature| -> Result<Scored, Box<dyn Error>> {
        // The higher a score is, the better.
        let score = -error(&creature, records)?;
        Ok(Scored { creature, score })
    };
    let mut best = scored(network(std::array::from_fn(|_| random() * 2.0 - 1.0))?)?;
    let mut before: Option<Scored> = None;
    let mut tried = 1;
    let mut steps = vec![(tried, -best.score)];
    while -best.score > GOAL && tried < MOST {
        let mut made = Vec::new();
        if remembers && let Some(before) = &before {
            // NEAT-AI's own fine-tuning. It looks at how the two networks differ, and
            // moves some of the numbers further the same way, by random amounts.
            let mut tuner = Tuner::new(best.clone(), false, StepSize::default());
            let log = &mut Log::default();
            made = tuner.improve(before, FROM_MEMORY, false, &mut random, &|| false, log)?;
            made.truncate(FROM_MEMORY);
        }
        while made.len() < AT_ONCE {
            made.push(changed(&best.creature, &mut random)?);
        }
        tried += made.len();
        let mut next: Option<Scored> = None;
        for creature in made {
            let new = scored(creature)?;
            if next.as_ref().is_none_or(|next| new.score > next.score) {
                next = Some(new);
            }
        }
        if let Some(next) = next
            && next.score > best.score
        {
            steps.push((tried, -next.score));
            before = Some(std::mem::replace(&mut best, next));
        }
    }
    Ok(steps)
}

/// `creature` with each of its weights and biases a little different.
fn changed(
    creature: &Creature,
    random: &mut dyn FnMut() -> f64,
) -> Result<Creature, Box<dyn Error>> {
    let mut near = |number: f64| number + (random() - 0.5) * 0.3;
    let structure = creature.structure();
    let neurons = structure.neurons.iter().map(|neuron| {
        let squash = neuron.squash.as_deref().unwrap_or("IDENTITY");
        (neuron.uuid.as_str(), squash, near(neuron.bias))
    });
    let neurons: Vec<_> = neurons.collect();
    let synapses = structure.synapses.iter().map(|synapse| {
        let (from, to) = (synapse.from_uuid.as_str(), synapse.to_uuid.as_str());
        (from, to, near(synapse.weight))
    });
    by_hand::network(2, &neurons, &synapses.collect::<Vec<_>>())
}

/// The mean squared error of `creature`'s answers.
fn error(creature: &Creature, records: &[TrainingRecord]) -> Result<f64, Box<dyn Error>> {
    let mut sum = 0.0;
    for record in records {
        let off = creature.activate(&record.inputs)?[0] - record.outputs[0];
        sum += f64::from(off).powi(2);
    }
    Ok(sum / records.len() as f64)
}

/// The network that makes the data.
fn teacher() -> Result<Creature, Box<dyn Error>> {
    network([1.6, -1.4, -1.5, 1.7, 0.3, -0.2, 1.8, -1.6, 0.1])
}

/// Two inputs, two hidden neurons and an output: four weights into the hidden neurons,
/// their two biases, two weights into the output, and its bias.
fn network(numbers: [f64; 9]) -> Result<Creature, Box<dyn Error>> {
    let [a, b, c, d, hidden_0, hidden_1, e, f, output] = numbers;
    let neurons = [
        ("hidden-0", "TANH", hidden_0),
        ("hidden-1", "TANH", hidden_1),
        ("output-0", "LOGISTIC", output),
    ];
    let synapses = [
        ("input-0", "hidden-0", a),
        ("input-0", "hidden-1", b),
        ("input-1", "hidden-0", c),
        ("input-1", "hidden-1", d),
        ("hidden-0", "output-0", e),
        ("hidden-1", "output-0", f),
    ];
    by_hand::network(2, &neurons, &synapses)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp(name: &str) -> std::path::PathBuf {
        let folder = format!("memetic-evolution-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        let data = folder.join("data/training.bin");
        let teacher = teacher().expect("a creature");
        training_data::write(&teacher, 256, 216_216, &data).expect("a file");
        folder
    }

    fn records(folder: &Path) -> Vec<TrainingRecord> {
        read_dir(&folder.join("data"), &TrainingDataConfig::new(2, 1)).expect("records")
    }

    #[test]
    fn a_memory_makes_the_search_shorter() {
        let folder = temp("search");
        let records = records(&folder);
        fs::remove_dir_all(folder).expect("the folder goes");
        let (mut without, mut with) = (0, 0);
        for seed in 1..=8 {
            let [forgets, remembers] = pair(seed, &records).expect("two searches");
            for search in [&forgets, &remembers] {
                assert!(search.last().is_some_and(|&(_, error)| error <= GOAL));
                assert!(search.is_sorted_by(|a, b| a.0 < b.0 && a.1 > b.1));
            }
            // They start from the same network.
            assert_eq!(forgets[0], remembers[0]);
            without += tried(&forgets);
            with += tried(&remembers);
        }
        assert!(with < without, "{with} {without}");
    }

    #[test]
    fn the_teacher_makes_no_error() {
        let folder = temp("teacher");
        let records = records(&folder);
        fs::remove_dir_all(folder).expect("the folder goes");
        assert_eq!(records.len(), 256);
        let right = error(&teacher().expect("a creature"), &records).expect("an error");
        let wrong = error(&network([0.0; 9]).expect("a creature"), &records).expect("an error");
        assert!(right < 1e-12 && wrong > 0.01, "{right} {wrong}");
    }

    #[test]
    fn evolution_uses_its_memory() {
        let folder = temp("learn");
        let (run, credit) = learn(OPTIONS, &folder).expect("a champion");
        let champion = fs::read_to_string(folder.join("champion.json")).expect("a file");
        let champion = Creature::from_json(&champion).expect("a creature");
        let records = records(&folder);
        assert!(folder.join("evolution_summary.svg").exists());
        fs::remove_dir_all(folder).expect("the folder goes");

        assert!(run.error <= TARGET_ERROR, "{}", run.error);
        assert_eq!(run.champion, Size::of(&champion));
        let error = error(&champion, &records).expect("an error");
        assert!((error - run.error).abs() < 1e-6, "{error} {}", run.error);
        assert!(credit.memory > 0, "{credit:?}");
    }

    #[test]
    fn the_chart_names_the_real_stop_conditions() {
        assert!(OPTIONS.contains(&format!("\"targetError\": {TARGET_ERROR},")));
        assert!(OPTIONS.contains(&format!("\"timeoutMinutes\": {TIMEOUT_MINUTES},")));
    }
}
