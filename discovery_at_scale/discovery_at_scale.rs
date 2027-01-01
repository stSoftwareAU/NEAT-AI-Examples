//! # Discovery at scale: how large does a network have to be?
//!
//! A large network gives the answers, and NEAT-AI sees only those. It has to find a
//! network of its own that gives the same ones. How large will that be, and how large a
//! network can it copy?
//!
//! 1. **Make the teachers.** They are random networks with 6 to 192 hidden neurons.
//! 2. **Ask** each of them 1,000 random questions, and write its answers as training data.
//! 3. **Evolve** a network for each teacher, three times over, for 500 generations at most.
//! 4. **Check** the champions with 1,000 questions that they have never seen.
//!
//! Run it with `cargo run --release --example discovery_at_scale`.

use std::error::Error;
use std::fs;
use std::path::{Path, PathBuf};

use neat_ai::evolve::events::{Happening, Note};
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::training_data::read_dir;
use neat_ai::neat_core::{Creature, TrainingDataConfig};
use neat_ai::random::Numbers;
use neat_ai_examples::line_chart::{Line, LineChart};
use neat_ai_examples::run_chart::Size;
use neat_ai_examples::{by_hand, training_data};

/// Every network here has six inputs and three outputs.
const INPUTS: usize = 6;
const OUTPUTS: usize = 3;

/// How many hidden neurons the teachers have, and the colour of each in the chart.
const TEACHERS: [(usize, &str); 6] = [
    (6, "#17becf"),
    (12, "#1f77b4"),
    (24, "#2ca02c"),
    (48, "#9467bd"),
    (96, "#ff7f0e"),
    (192, "#d62728"),
];

/// How to evolve. Without training a run with the same seed gives the same network, and
/// all that it learns comes from mutation and breeding.
const OPTIONS: &str = r#"{
    "populationSize": 32,
    "mutationRate": 0.6,
    "mutationAmount": 3,
    "costOfGrowth": 0,
    "trainPerGen": 0,
    "targetError": 0.005,
    "iterations": 500,
    "timeoutMinutes": 5,
    "discoverySampleRate": -1
}"#;

/// How many runs there are for each teacher. Luck decides a single one.
const RUNS: u32 = 3;

fn main() -> Result<(), Box<dyn Error>> {
    println!("🔬 Discovery at scale: how large does a network have to be?\n");
    let folder = Path::new(".discovery-at-scale");

    println!("The teacher, and the champion that learned from its answers (mean of {RUNS} runs):");
    println!("  Neurons  Synapses    Average   Neurons  Synapses   Error   New   Generations");
    let mut errors = Vec::new();
    for (hidden, colour) in TEACHERS {
        // Steps 1 and 2.
        let teacher = teacher(hidden, 1)?;
        let size = Size::of(&teacher);
        let folder = folder.join(format!("{hidden}-hidden"));
        let questions = Questions::write(&teacher, &folder)?;
        fs::write(folder.join("teacher.json"), teacher.to_json()?)?;

        // Steps 3 and 4.
        let mut runs = Vec::new();
        for seed in 1..=RUNS {
            runs.push(learn(OPTIONS, seed, &questions)?);
        }
        let mean =
            |number: fn(&Learned) -> f64| runs.iter().map(number).sum::<f64>() / f64::from(RUNS);
        println!(
            "  {:>7}  {:>8}  {:>9.4}  {:>8.0}  {:>8.0}  {:.4}  {:.4}  {:>6.0}",
            size.neurons,
            size.synapses,
            questions.average()?,
            mean(|run| Size::of(&run.champion).neurons as f64),
            mean(|run| Size::of(&run.champion).synapses as f64),
            mean(|run| run.error),
            mean(|run| run.new_error),
            mean(|run| run.errors.len() as f64),
        );
        let first = runs.swap_remove(0);
        fs::write(folder.join("champion.json"), first.champion.to_json()?)?;
        errors.push((format!("{hidden} hidden neurons"), colour, first.errors));
    }

    let lines = errors.iter().map(|(name, colour, points)| Line {
        name,
        colour,
        points,
    });
    let chart = LineChart {
        title: "Learning from a small teacher and from a large one",
        across: "generations",
        up: "error of the best network",
        lines: &lines.collect::<Vec<_>>(),
    };
    fs::write(folder.join("errors.svg"), chart.svg()?)?;
    println!("\nThe networks and the chart are in {}.", folder.display());
    Ok(())
}

/// A random network with so many `hidden` neurons. Every neuron sends to about three of
/// ten that come after it. The same `seed` gives the same network.
fn teacher(hidden: usize, seed: u32) -> Result<Creature, Box<dyn Error>> {
    let numbers = Numbers::new(Some(seed));
    let between = |low: f64, high: f64| low + numbers.next() * (high - low);

    let names: Vec<String> = [("input", INPUTS), ("hidden", hidden), ("output", OUTPUTS)]
        .into_iter()
        .flat_map(|(kind, count)| (0..count).map(move |place| format!("{kind}-{place}")))
        .collect();
    let senders = INPUTS + hidden;
    let neurons = names.iter().enumerate().skip(INPUTS).map(|(place, name)| {
        let squash = if place < senders { "TANH" } else { "LOGISTIC" };
        (name.as_str(), squash, between(-0.2, 0.2))
    });
    let neurons: Vec<_> = neurons.collect();

    let mut pairs = Vec::new();
    for from in 0..senders {
        let after = INPUTS.max(from + 1)..names.len();
        pairs.extend(after.map(|to| (from, to)).filter(|_| numbers.next() < 0.3));
    }
    // Nobody is left out: each neuron hears from one before it, and tells one after it.
    for to in INPUTS..names.len() {
        if !pairs.iter().any(|pair| pair.1 == to) {
            pairs.push((between(0.0, to.min(senders) as f64) as usize, to));
        }
    }
    for from in 0..senders {
        if !pairs.iter().any(|pair| pair.0 == from) {
            let after = INPUTS.max(from + 1) as f64;
            pairs.push((from, between(after, names.len() as f64) as usize));
        }
    }
    pairs.sort_unstable();
    let synapses = pairs.iter().map(|&(from, to)| {
        let (from, to) = (names[from].as_str(), names[to].as_str());
        (from, to, between(-1.0, 1.0))
    });
    by_hand::network(INPUTS, &neurons, &synapses.collect::<Vec<_>>())
}

/// What a teacher was asked, in two folders.
struct Questions {
    /// To learn from.
    data: PathBuf,
    /// To check with, and never shown while learning.
    new: PathBuf,
}

impl Questions {
    /// Asks `teacher`, and writes its answers in `folder`.
    fn write(teacher: &Creature, folder: &Path) -> Result<Self, Box<dyn Error>> {
        let questions = Self {
            data: folder.join("data"),
            new: folder.join("new"),
        };
        training_data::write(teacher, 1000, 1, &questions.data.join("training.bin"))?;
        training_data::write(teacher, 1000, 2, &questions.new.join("checking.bin"))?;
        Ok(questions)
    }

    /// The mean squared error of `answer` to the new questions.
    fn error(
        &self,
        mut answer: impl FnMut(&[f32]) -> Result<Vec<f32>, Box<dyn Error>>,
    ) -> Result<f64, Box<dyn Error>> {
        let records = read_dir(&self.new, &TrainingDataConfig::new(INPUTS, OUTPUTS))?;
        let mut sum = 0.0;
        for record in &records {
            let pairs = answer(&record.inputs)?.into_iter().zip(&record.outputs);
            sum += pairs
                .map(|(said, right)| (f64::from(said) - f64::from(*right)).powi(2))
                .sum::<f64>();
        }
        Ok(sum / (records.len() * OUTPUTS) as f64)
    }

    /// The error of giving the teacher's average answer to everything. Whoever does no
    /// better has learned nothing.
    fn average(&self) -> Result<f64, Box<dyn Error>> {
        let records = read_dir(&self.data, &TrainingDataConfig::new(INPUTS, OUTPUTS))?;
        let mut average = vec![0.0; OUTPUTS];
        for record in &records {
            for (sum, output) in average.iter_mut().zip(&record.outputs) {
                *sum += *output / records.len() as f32;
            }
        }
        self.error(|_| Ok(average.clone()))
    }
}

/// What came of a run.
struct Learned {
    champion: Creature,
    /// Its error on the questions that it learned from.
    error: f64,
    /// Its error on the new ones.
    new_error: f64,
    /// The error of the best network after each generation.
    errors: Vec<(usize, f64)>,
}

/// Evolves a network that answers `questions` as their teacher does.
fn learn(options: &str, seed: u32, questions: &Questions) -> Result<Learned, Box<dyn Error>> {
    // The answers are from 0 to 1, and with this cost the first network's are too.
    let cost = "BINARY_CROSS_ENTROPY";
    let first = training_data::first_network(&questions.data, INPUTS, OUTPUTS, cost, seed)?;
    let options = options.replacen('{', &format!("{{ \"seed\": {seed},"), 1);
    let setup = Setup::new(options.parse()?, Judge::Data(questions.data.clone()));
    let mut errors = Vec::new();
    let ended = evolve(setup, first, Vec::new(), |note| {
        if let Note::Event(event) = note
            && let Happening::GenerationComplete(now) = event.what
        {
            // With no cost of growth the score is 1 - error.
            errors.push((now.generation as usize, 1.0 - now.best_fitness));
        }
    })?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    Ok(Learned {
        champion: Creature::clone(&champion),
        error: ended.result?.error,
        new_error: questions.error(|inputs| Ok(champion.activate(inputs)?))?,
        errors,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An empty folder, for one test only.
    fn temp(name: &str) -> PathBuf {
        let name = format!("discovery-at-scale-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_teacher_uses_all_its_neurons() {
        for (hidden, _) in TEACHERS {
            for seed in 1..=3 {
                let teacher = teacher(hidden, seed).expect("a teacher");
                let network = teacher.structure();
                assert_eq!(network.neurons.len(), hidden + OUTPUTS);
                let hears = |to: &str| network.synapses.iter().any(|one| one.to_uuid == to);
                let tells = |from: &str| network.synapses.iter().any(|one| one.from_uuid == from);
                for neuron in &network.neurons {
                    let name = neuron.uuid.as_str();
                    assert!(hears(name), "{name}");
                    assert!(name.starts_with("output-") || tells(name), "{name}");
                }
                for input in 0..INPUTS {
                    assert!(tells(&format!("input-{input}")), "{input}");
                }
            }
        }
    }

    #[test]
    fn a_seed_says_which_teacher_it_is() {
        let json = |seed| teacher(24, seed).expect("a teacher").to_json();
        assert_eq!(json(1).expect("json"), json(1).expect("json"));
        assert_ne!(json(1).expect("json"), json(2).expect("json"));
    }

    #[test]
    fn a_teacher_makes_no_mistakes_in_its_own_answers() {
        let folder = temp("itself");
        let teacher = teacher(12, 1).expect("a teacher");
        let questions = Questions::write(&teacher, &folder).expect("questions");
        let itself = questions.error(|inputs| Ok(teacher.activate(inputs)?));
        let average = questions.average().expect("an error");
        let zero = questions
            .error(|_| Ok(vec![0.0; OUTPUTS]))
            .expect("an error");
        let _ = fs::remove_dir_all(&folder);
        assert_eq!(itself.expect("an error"), 0.0);
        assert!(average > 0.001 && average < zero, "{average} and {zero}");
    }

    #[test]
    fn a_smaller_network_gives_the_same_answers() {
        let folder = temp("learn");
        let teacher = teacher(48, 1).expect("a teacher");
        let questions = Questions::write(&teacher, &folder).expect("questions");
        let learned = learn(OPTIONS, 1, &questions).expect("a run");
        let average = questions.average().expect("an error");
        let _ = fs::remove_dir_all(&folder);

        assert!(learned.error <= 0.005, "{}", learned.error);
        assert!(learned.new_error < average / 8.0, "{}", learned.new_error);
        let &(generations, last) = learned.errors.last().expect("generations");
        assert_eq!(generations, learned.errors.len());
        assert!((last - learned.error).abs() < 0.0001, "{last}");
        let (small, large) = (Size::of(&learned.champion), Size::of(&teacher));
        assert!(small.neurons < large.neurons, "{}", small.neurons);
        assert!(small.synapses < large.synapses / 2, "{}", small.synapses);
    }
}
