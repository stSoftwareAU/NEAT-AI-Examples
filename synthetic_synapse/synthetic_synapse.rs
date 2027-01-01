//! # Synthetic synapses: let training try the connections that a network lacks
//!
//! Training changes the weights of the synapses that are there. It can never find out that
//! one is missing. This example lets NEAT-AI's trainer try the missing ones as well.
//!
//! 1. **Make the data.** A network made at random, the teacher, answers 256 random
//!    questions.
//! 2. **Make ten sparse networks** to learn the same answers. Each has 36 of the 84
//!    synapses that would fit between its layers.
//! 3. **Train** each of them twice, in the same way. The first time, the trainer has only
//!    the synapses that are there. The second time, it also tries those that are missing.
//! 4. **Save** the trained networks, and a chart.
//!
//! Run it with `cargo run --release --example synthetic_synapse`.

use std::error::Error;
use std::fs;
use std::path::Path;

use neat_ai::neat_core::first_creature::{Layer, Layers};
use neat_ai::neat_core::training_data::read_dir;
use neat_ai::neat_core::{Creature, JsonValue, TrainingDataConfig, TrainingRecord};
use neat_ai::random::Numbers;
use neat_ai::training::finish::Finish;
use neat_ai::training::request::{Config, Plan};
use neat_ai::training::run::train_and_finish;
use neat_ai::training::settings::Settings;
use neat_ai_examples::line_chart::{Line, LineChart};
use neat_ai_examples::training_data;

const INPUTS: usize = 5;
const OUTPUTS: usize = 2;

/// How many networks to train. One could be lucky.
const NETWORKS: u32 = 10;

/// How many times each network goes to the trainer. Every time, the trainer tries the
/// synapses that are missing then.
const ROUNDS: u32 = 20;

/// How many times the trainer goes through the data each time.
const EPOCHS: f64 = 20.0;

fn main() -> Result<(), Box<dyn Error>> {
    println!("🧬 Synthetic synapses: let training try the connections that a network lacks\n");
    let folder = Path::new(".synthetic-synapse");
    let data = folder.join("data");

    // Step 1.
    let teacher = random_network(8, 7)?;
    training_data::write(&teacher, 256, 7, &data.join("training.bin"))?;
    // These are only to check the result. The trainer never sees them.
    training_data::write(&teacher, 1000, 8, &folder.join("new/records.bin"))?;
    let read = |data: &Path| read_dir(data, &TrainingDataConfig::new(INPUTS, OUTPUTS));
    let (records, new) = (read(&data)?, read(&folder.join("new"))?);

    println!("Errors on 1,000 new questions, and how many synapses the network has then:\n");
    println!("  network  untrained        only its own     also the missing");
    let (mut own, mut also) = (Vec::new(), Vec::new());
    for network in 1..=NETWORKS {
        // Step 2.
        let sparse = sparse_network(network)?;
        // Step 3.
        let one = train(&sparse, &data, &records, network, false)?;
        let other = train(&sparse, &data, &records, network, true)?;
        let about = |network: &Creature| -> Result<String, Box<dyn Error>> {
            let error = error(network, &new)?;
            Ok(format!(
                "{error:.4}, {}",
                network.structure().synapses.len()
            ))
        };
        let last = |networks: &[Creature]| networks.last().map_or(Ok(String::new()), about);
        let before = about(&sparse)?;
        println!(
            "  {network:>7}  {before:<15}  {:<15}  {}",
            last(&one)?,
            last(&other)?
        );
        for (name, rounds) in [("own", &one), ("also", &other)] {
            let trained = rounds.last().ok_or("no rounds")?;
            fs::write(
                folder.join(format!("{name}-{network}.json")),
                trained.to_json()?,
            )?;
        }
        own.push(one);
        also.push(other);
    }

    // Step 4.
    let ways = [
        ("only its own synapses", "#d62728", &own),
        ("also the missing ones", "#2ca02c", &also),
    ];
    println!("\nThe average of the ten:");
    let mut lines = Vec::new();
    for (name, colour, networks) in ways {
        let points = average(networks, &new)?;
        if let Some((_, error)) = points.last() {
            println!("  {name}: {error:.4}");
        }
        lines.push((name, colour, points));
    }
    let lines = lines.iter().map(|(name, colour, points)| Line {
        name,
        colour,
        points,
    });
    let chart = LineChart {
        title: "Training with and without the missing synapses",
        across: "times that the networks were trained",
        up: "mean squared error on new questions",
        lines: &lines.collect::<Vec<_>>(),
    };
    fs::write(folder.join("training.svg"), chart.svg()?)?;
    println!("\nThe networks and the chart are in {}.", folder.display());
    Ok(())
}

/// A network with one layer of `hidden` neurons and every synapse that fits between the
/// layers. The same `seed` gives the same weights.
fn random_network(hidden: usize, seed: u32) -> Result<Creature, Box<dyn Error>> {
    let layers = Layers {
        hidden: vec![Layer {
            neurons: hidden,
            squash: Some("TANH".into()),
        }],
        output_squash: Some("IDENTITY".into()),
    };
    let numbers = Numbers::new(Some(seed));
    let mut random = || numbers.next();
    Ok(Creature::with_layers(
        INPUTS,
        OUTPUTS,
        &layers,
        &mut random,
    )?)
}

/// Step 2: a network with twelve hidden neurons. Each listens to two of the inputs and
/// speaks to one of the outputs.
fn sparse_network(seed: u32) -> Result<Creature, Box<dyn Error>> {
    let mut network = random_network(12, seed)?;
    let numbers = Numbers::new(Some(seed));
    let mut structure = network.structure().clone();
    let hidden = structure.neurons.len() - OUTPUTS;
    for (at, neuron) in structure.neurons[..hidden].iter().enumerate() {
        let first = (numbers.next() * INPUTS as f64) as usize;
        let second = first + 1 + (numbers.next() * (INPUTS - 1) as f64) as usize;
        let inputs = [first, second % INPUTS].map(|input| format!("input-{input}"));
        let output = &structure.neurons[hidden + at % OUTPUTS].uuid;
        structure.synapses.retain(|synapse| {
            (synapse.to_uuid != neuron.uuid || inputs.contains(&synapse.from_uuid))
                && (synapse.from_uuid != neuron.uuid || synapse.to_uuid == *output)
        });
    }
    network.replace_structure(structure);
    Ok(network)
}

/// Step 3: trains `network` with the records in the folder `data`, and answers what it is
/// like at first and after each round.
///
/// With `try_missing`, NEAT-AI first adds every synapse that is missing between two
/// neighbouring layers, with weight 0. So the answers stay the same until the trainer
/// changes such a weight. Those that are still 0 after the training go again.
fn train(
    network: &Creature,
    data: &Path,
    records: &[TrainingRecord],
    seed: u32,
    try_missing: bool,
) -> Result<Vec<Creature>, Box<dyn Error>> {
    let data = fs::canonicalize(data)?;
    let data = data.to_string_lossy();
    let numbers = Numbers::new(Some(seed));
    let mut networks = vec![network.clone()];
    for round in 0..ROUNDS {
        let now = &networks[networks.len() - 1];
        let JsonValue::Object(json) = JsonValue::parse(&now.to_json()?)? else {
            return Err("a network is a JSON object".into());
        };
        let plan = Plan {
            records: records.len() as f64,
            settings: Settings {
                iterations: EPOCHS,
                target_error: 1e-7,
                training_sample_rate: 1.0,
                timeout_ts: 0.0, // never
            },
            // What NEAT-AI takes when nobody says anything else.
            config: Config {
                disable_random_samples: false,
                learning_rate: 0.01,
                learning_rate_strategy: "fixed",
                learning_rate_decay: 0.95,
                normalise_gradients: false,
                maximum_bias_adjustment_scale: 1.0,
                maximum_weight_adjustment_scale: 1.0,
            },
            training_data: &data,
            trace_store: None,
            cost: "MSE",
            // `None` lets NEAT-AI choose, by the seed. `README.md` says between what.
            trainer: None,
            output_weights: None,
            drawn_seed: f64::from(seed * 100 + round),
            seed_override: None,
            step_scale_override: None,
        };
        let how = Finish {
            try_connections: try_missing,
            plank_constant: 1e-7,
            feedback_loop: false,
        };
        let before = error(now, records)?;
        let random = &mut || numbers.next();
        let done = train_and_finish(&json, plan, Some(before), &how, random, &|| 0.0)?;
        // There is no better network when the training didn't help.
        let next = done.finished.map(|finished| finished.creature);
        networks.push(next.unwrap_or_else(|| now.clone()));
    }
    Ok(networks)
}

/// For every round, the average error of the `networks` after it.
fn average(
    networks: &[Vec<Creature>],
    records: &[TrainingRecord],
) -> Result<Vec<(usize, f64)>, Box<dyn Error>> {
    let mut points: Vec<(usize, f64)> = (0..=ROUNDS as usize).map(|round| (round, 0.0)).collect();
    for rounds in networks {
        for ((_, sum), network) in points.iter_mut().zip(rounds) {
            *sum += error(network, records)? / networks.len() as f64;
        }
    }
    Ok(points)
}

/// The mean squared error of `network`.
fn error(network: &Creature, records: &[TrainingRecord]) -> Result<f64, Box<dyn Error>> {
    let mut sum = 0.0;
    for record in records {
        let answers = network.activate(&record.inputs)?;
        let pairs = answers.iter().zip(&record.outputs);
        sum += pairs.map(|(a, b)| f64::from(a - b).powi(2)).sum::<f64>();
    }
    Ok(sum / (records.len() * OUTPUTS) as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_sparse_network_has_two_ways_in_and_one_way_out_of_each_hidden_neuron() {
        let network = sparse_network(1).expect("a network");
        let structure = network.structure();
        assert_eq!(
            (structure.neurons.len(), structure.synapses.len()),
            (14, 36)
        );
        for neuron in &structure.neurons[..12] {
            let synapses = structure.synapses.iter();
            let (into, out): (Vec<_>, Vec<_>) = synapses
                .filter(|s| s.to_uuid == neuron.uuid || s.from_uuid == neuron.uuid)
                .partition(|s| s.to_uuid == neuron.uuid);
            assert_eq!((into.len(), out.len()), (2, 1));
        }
        let full = random_network(12, 1).expect("a network");
        assert_eq!(full.structure().synapses.len(), 84);
    }

    #[test]
    fn a_network_learns_more_when_training_tries_the_missing_synapses() {
        let folder = format!("synthetic-synapse-{}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        let (data, new) = (folder.join("data"), folder.join("new"));
        let teacher = random_network(8, 7).expect("a teacher");
        training_data::write(&teacher, 256, 7, &data.join("training.bin")).expect("a file");
        training_data::write(&teacher, 1000, 8, &new.join("records.bin")).expect("a file");
        let read = |data: &Path| read_dir(data, &TrainingDataConfig::new(INPUTS, OUTPUTS));
        let (records, new) = (read(&data).unwrap(), read(&new).unwrap());
        for network in 1..=3 {
            let sparse = sparse_network(network).expect("a network");
            let [own, also] = [false, true].map(|try_missing| {
                let rounds = train(&sparse, &data, &records, network, try_missing);
                let rounds = rounds.expect("rounds");
                assert_eq!(rounds.len(), ROUNDS as usize + 1);
                rounds.into_iter().next_back().expect("a network")
            });
            assert_eq!(own.structure().synapses.len(), 36);
            assert!(also.structure().synapses.len() > 36);
            let error = |network| error(network, &new).expect("an error");
            assert!(error(&also) < error(&own) && error(&own) < error(&sparse));
        }
        fs::remove_dir_all(folder).expect("the folder goes");
    }
}
