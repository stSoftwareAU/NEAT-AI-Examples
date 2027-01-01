//! # Neuron pruning: take a neuron out, and let others stand in for it
//!
//! An evolved network often has more neurons than it needs. Taking one out leaves a gap:
//! the neurons that listened to it get a smaller or a larger sum than before. This
//! example shows how to fill that gap with what was measured while the network answered.
//!
//! 1. **Make the data.** A network made by hand, the teacher, answers 256 random
//!    questions. It needs only two hidden neurons.
//! 2. **Evolve** a network for the same data, that starts with far more: sixteen.
//! 3. **Prune** the champion, one neuron after the other, until none is left. Do that
//!    three times, with three ways to fill the gap, and compare.
//! 4. **Save** the smallest network that still answers well, and a chart.
//!
//! Run it with `cargo run --release --example neuron_pruning`.

use std::error::Error;
use std::fs;
use std::path::Path;

use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::first_creature::{Layer, Layers};
use neat_ai::neat_core::prune_neuron::PruneError;
use neat_ai::neat_core::training_data::read_dir;
use neat_ai::neat_core::{
    Creature, CreatureExport, ProxyStats, PruneStats, TrainingDataConfig, TrainingRecord,
    compile_creature, fold_constants, prune_neuron,
};
use neat_ai::random::Numbers;
use neat_ai_examples::line_chart::{Line, LineChart};
use neat_ai_examples::{by_hand, training_data};

/// How to evolve. With `costOfGrowth` 0, nothing makes the network smaller, so there is
/// something to prune. `getting_started` and `intelligent_design` explain the options.
const OPTIONS: &str = r#"{
    "seed": 2,
    "populationSize": 24,
    "costOfGrowth": 0,
    "mutationRate": 0.6,
    "mutationAmount": 3,
    "targetError": 0.005,
    "iterations": 5000,
    "timeoutMinutes": 5,
    "discoverySampleRate": -1
}"#;

/// The network may be pruned until its mean squared error is more than this.
const LIMIT: f64 = 0.01;

/// How to fill the gap that a neuron leaves.
#[derive(Clone, Copy, PartialEq)]
enum Way {
    /// Not at all.
    Cut,
    /// Every neuron that listened to it gets what it said on average, in its bias.
    Average,
    /// The same, and the neuron that is most like it speaks up for the rest. The weights
    /// of its synapses change for that.
    StandIn,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("✂️ Neuron pruning: take a neuron out, and let others stand in for it\n");
    let folder = Path::new(".neuron-pruning");
    let data = folder.join("data");

    // Step 1.
    let teacher = teacher()?;
    training_data::write(&teacher, 256, 7, &data.join("training.bin"))?;
    // These are only to check the result. Neither evolution nor pruning sees them.
    training_data::write(&teacher, 1000, 8, &folder.join("new/records.bin"))?;
    let read = |data: &Path| read_dir(data, &TrainingDataConfig::new(4, 2));
    let (records, new) = (read(&data)?, read(&folder.join("new"))?);

    // Step 2.
    println!("Evolving a network...");
    let champion = learn(OPTIONS, &data)?;
    fs::write(folder.join("champion.json"), champion.to_json()?)?;
    print_about("The champion", champion.structure(), &records, &new)?;

    // Step 3.
    println!("\nPruning it, for as long as the error is {LIMIT} or less:");
    let ways = [
        ("leave the gap", "#d62728", Way::Cut),
        ("fill it with the average", "#1f77b4", Way::Average),
        ("average and a stand-in", "#2ca02c", Way::StandIn),
    ];
    let mut lines = Vec::new();
    for (name, colour, way) in ways {
        let steps = prune(champion.structure(), &records, way)?;
        let small = smallest(&steps);
        let (from, to) = (hidden(&steps[0].creature), hidden(&small.creature));
        println!("  {name:<25} {from} hidden neurons become {to}");
        let points = steps
            .iter()
            .map(|step| (from - hidden(&step.creature), step.error));
        lines.push((
            name,
            colour,
            points.collect::<Vec<_>>(),
            small.creature.clone(),
        ));
    }

    // Step 4.
    let (.., small) = lines.last().ok_or("no way to prune")?;
    println!();
    print_about("The pruned network", small, &records, &new)?;
    let mut pruned = champion;
    pruned.replace_structure(small.clone());
    fs::write(folder.join("pruned.json"), pruned.to_json()?)?;
    let lines = lines.iter().map(|(name, colour, points, _)| Line {
        name,
        colour,
        points,
    });
    let chart = LineChart {
        title: "Three ways to take neurons out",
        across: "hidden neurons taken out",
        up: "mean squared error",
        lines: &lines.collect::<Vec<_>>(),
    };
    fs::write(folder.join("pruning.svg"), chart.svg()?)?;
    println!("\nThe networks and the chart are in {}.", folder.display());
    Ok(())
}

fn print_about(
    name: &str,
    creature: &CreatureExport,
    records: &[TrainingRecord],
    new: &[TrainingRecord],
) -> Result<(), Box<dyn Error>> {
    let (hidden, synapses) = (hidden(creature), creature.synapses.len());
    println!("  {name} has {hidden} hidden neurons and {synapses} synapses.");
    println!("  Error: {:.4}", error(creature, records)?);
    println!(
        "  Error on 1,000 new questions: {:.4}",
        error(creature, new)?
    );
    Ok(())
}

/// The network that makes the data.
fn teacher() -> Result<Creature, Box<dyn Error>> {
    let neurons = [
        ("hidden-0", "TANH", 0.3),
        ("hidden-1", "TANH", -0.4),
        ("output-0", "IDENTITY", 0.1),
        ("output-1", "IDENTITY", -0.2),
    ];
    let synapses = [
        ("input-0", "hidden-0", 1.5),
        ("input-1", "hidden-0", -2.0),
        ("input-0", "hidden-1", -0.7),
        ("input-2", "hidden-1", 1.8),
        ("input-3", "hidden-1", 1.2),
        ("hidden-0", "output-0", 1.0),
        ("hidden-1", "output-0", -0.6),
        ("hidden-0", "output-1", 0.5),
        ("hidden-1", "output-1", 0.9),
    ];
    by_hand::network(4, &neurons, &synapses)
}

/// Step 2: evolves a network for `data`, from one with sixteen hidden neurons. They answer
/// from 0 to 1, so the average of what one says is well above 0.
fn learn(options: &str, data: &Path) -> Result<Creature, Box<dyn Error>> {
    let layers = Layers {
        hidden: vec![Layer {
            neurons: 16,
            squash: Some("LOGISTIC".into()),
        }],
        output_squash: Some("IDENTITY".into()),
    };
    let numbers = Numbers::new(Some(2));
    let first = Creature::with_layers(4, 2, &layers, &mut || numbers.next())?;
    let setup = Setup::new(options.parse()?, Judge::Data(data.into()));
    let ended = evolve(setup, first, Vec::new(), |_| {})?;
    ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    Ok(Creature::clone(&champion))
}

/// The name of an input or a neuron, and what it said for every record.
type Said = (String, Vec<f64>);

/// A network on the way from the champion to one with no hidden neurons.
struct Step {
    creature: CreatureExport,
    error: f64,
}

/// Step 3: takes hidden neurons out of `creature` until none is left. Every time it takes
/// out the one that the network misses least.
fn prune(
    creature: &CreatureExport,
    records: &[TrainingRecord],
    way: Way,
) -> Result<Vec<Step>, Box<dyn Error>> {
    let mut steps = vec![Step {
        creature: creature.clone(),
        error: error(creature, records)?,
    }];
    while let Some(now) = steps.last().map(|step| &step.creature)
        && hidden(now) > 0
    {
        let said = listen(now, records)?;
        let mut best: Option<Step> = None;
        for neuron in now.neurons.iter().filter(|n| n.neuron_type == "hidden") {
            let creature = without(now, &neuron.uuid, &said, way)?;
            let error = error(&creature, records)?;
            if best.as_ref().is_none_or(|best| error < best.error) {
                best = Some(Step { creature, error });
            }
        }
        steps.extend(best);
    }
    Ok(steps)
}

/// The last step before the error went over the limit.
fn smallest(steps: &[Step]) -> &Step {
    let over = steps.iter().position(|step| step.error > LIMIT);
    &steps[over.unwrap_or(steps.len()).max(1) - 1]
}

/// `creature` without one of its hidden neurons. `said` is what each neuron and each input
/// said for every record.
fn without(
    creature: &CreatureExport,
    neuron: &str,
    said: &[Said],
    way: Way,
) -> Result<CreatureExport, PruneError> {
    let of = |name: &str| said.iter().find(|(uuid, _)| uuid == name);
    let stats = of(neuron).filter(|_| way != Way::Cut).map(|(_, values)| {
        let mut stats = PruneStats::mean(mean(values));
        stats.variance = Some(covariance(values, values));
        if way == Way::StandIn {
            stats.proxy = stand_in(creature, neuron, values, said);
        }
        stats
    });
    let pruned = prune_neuron(creature, neuron, stats.as_ref())?;
    // A neuron that heard only this one never changes now. It goes as well.
    Ok(fold_constants(&pruned.creature).creature)
}

/// The neuron or input that is most like `neuron`, among those that every listener of
/// `neuron` hears already.
fn stand_in(
    creature: &CreatureExport,
    neuron: &str,
    values: &[f64],
    said: &[Said],
) -> Option<ProxyStats> {
    let hears = |to: &str, from: &str| {
        let mut synapses = creature.synapses.iter();
        synapses.any(|synapse| synapse.to_uuid == to && synapse.from_uuid == from)
    };
    let synapses = creature.synapses.iter();
    let listeners = synapses.filter(|synapse| synapse.from_uuid == neuron);
    let listeners: Vec<&str> = listeners.map(|synapse| &*synapse.to_uuid).collect();
    let others = said.iter().filter(|(other, _)| {
        other != neuron && listeners.iter().all(|listener| hears(listener, other))
    });
    let others = others.map(|(uuid, theirs)| ProxyStats {
        uuid: uuid.clone(),
        mean_activation: mean(theirs),
        variance: covariance(theirs, theirs),
        covariance: covariance(values, theirs),
    });
    // How much of what `neuron` says can be told from what the other one says.
    let told = |other: &ProxyStats| other.covariance.powi(2) / other.variance;
    others
        .filter(|other| other.variance > 1e-9)
        .max_by(|a, b| told(a).total_cmp(&told(b)))
}

/// What every input and neuron of `creature` says for each of the `records`.
fn listen(
    creature: &CreatureExport,
    records: &[TrainingRecord],
) -> Result<Vec<Said>, Box<dyn Error>> {
    let inputs = (0..creature.input).map(|input| format!("input-{input}"));
    let neurons = creature.neurons.iter().map(|neuron| neuron.uuid.clone());
    let names = inputs.chain(neurons);
    let mut said: Vec<_> = names.map(|name| (name, Vec::new())).collect();
    let mut network = compile_creature(creature)?;
    for record in records {
        network.activate(&record.inputs, creature.output);
        for ((_, values), &now) in said.iter_mut().zip(network.activations()) {
            values.push(f64::from(now));
        }
    }
    Ok(said)
}

fn mean(values: &[f64]) -> f64 {
    values.iter().sum::<f64>() / values.len() as f64
}

/// How much two lists of numbers go up and down together. Of a list with itself it is the
/// variance.
fn covariance(one: &[f64], other: &[f64]) -> f64 {
    let (a, b) = (mean(one), mean(other));
    let together = one.iter().zip(other).map(|(x, y)| (x - a) * (y - b));
    together.sum::<f64>() / one.len() as f64
}

/// The mean squared error of `creature`.
fn error(creature: &CreatureExport, records: &[TrainingRecord]) -> Result<f64, Box<dyn Error>> {
    let mut network = compile_creature(creature)?;
    let mut sum = 0.0;
    for record in records {
        let answers = network.activate(&record.inputs, creature.output);
        let pairs = answers.iter().zip(&record.outputs);
        sum += pairs.map(|(a, b)| f64::from(a - b).powi(2)).sum::<f64>();
    }
    Ok(sum / (records.len() * creature.output) as f64)
}

fn hidden(creature: &CreatureExport) -> usize {
    let neurons = creature.neurons.iter();
    neurons.filter(|n| n.neuron_type == "hidden").count()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 200 questions, and what `creature` answers.
    fn records(creature: &Creature) -> Vec<TrainingRecord> {
        let numbers = Numbers::new(Some(3));
        let record = |_| {
            let inputs = (0..creature.structure().input).map(|_| numbers.next() as f32);
            let inputs: Vec<f32> = inputs.collect();
            let outputs = creature.activate(&inputs).expect("an answer");
            TrainingRecord { inputs, outputs }
        };
        (0..200).map(record).collect()
    }

    fn names(creature: &CreatureExport) -> Vec<&str> {
        creature.neurons.iter().map(|n| &*n.uuid).collect()
    }

    #[test]
    fn neurons_that_never_change_go_first_and_cost_nothing() {
        // The inputs are from 0 to 1. So hidden-0 is always 0, and with it hidden-1 is
        // always tanh(0.5). hidden-2 hears nothing but its bias. Only hidden-3 works.
        let neurons = [
            ("hidden-0", "RELU", -3.0),
            ("hidden-1", "TANH", 0.5),
            ("hidden-2", "LOGISTIC", 0.8),
            ("hidden-3", "TANH", 0.1),
            ("output-0", "IDENTITY", 0.0),
        ];
        let synapses = [
            ("input-0", "hidden-0", 2.0),
            ("input-1", "hidden-0", -1.0),
            ("hidden-0", "hidden-1", 4.0),
            ("input-1", "hidden-2", 0.0),
            ("input-0", "hidden-3", 1.0),
            ("input-1", "hidden-3", -2.0),
            ("hidden-1", "output-0", 1.5),
            ("hidden-2", "output-0", -2.0),
            ("hidden-3", "output-0", 1.0),
        ];
        let creature = by_hand::network(2, &neurons, &synapses).expect("a creature");
        let records = records(&creature);
        for way in [Way::Average, Way::StandIn] {
            let steps = prune(creature.structure(), &records, way).expect("steps");
            let lean = steps.iter().rfind(|step| hidden(&step.creature) == 1);
            let lean = lean.expect("a step with one hidden neuron");
            assert_eq!(names(&lean.creature), ["hidden-3", "output-0"]);
            assert!(lean.error < 1e-12, "{}", lean.error);
            assert_eq!(hidden(&steps[steps.len() - 1].creature), 0);
        }
        let steps = prune(creature.structure(), &records, Way::Cut).expect("steps");
        let lean = steps.iter().rfind(|step| hidden(&step.creature) == 1);
        assert!(lean.expect("a step").error > 0.01);
    }

    #[test]
    fn a_twin_stands_in_for_the_whole_neuron() {
        // hidden-1 says the opposite of hidden-0.
        let neurons = [
            ("hidden-0", "TANH", 0.5),
            ("hidden-1", "TANH", -0.5),
            ("output-0", "IDENTITY", 0.0),
        ];
        let synapses = [
            ("input-0", "hidden-0", 2.0),
            ("input-0", "hidden-1", -2.0),
            ("hidden-0", "output-0", 1.0),
            ("hidden-1", "output-0", -0.5),
        ];
        let creature = by_hand::network(1, &neurons, &synapses).expect("a creature");
        let records = records(&creature);
        let after_one = |way| prune(creature.structure(), &records, way).expect("steps")[1].error;
        let (cut, average, stand_in) = (
            after_one(Way::Cut),
            after_one(Way::Average),
            after_one(Way::StandIn),
        );
        assert!(stand_in < 1e-12, "{stand_in}");
        assert!(1e-4 < average && average < cut, "{average} {cut}");
    }

    #[test]
    fn what_was_measured_keeps_the_network_small() {
        let folder = format!("neuron-pruning-{}", std::process::id());
        let data = std::env::temp_dir().join(folder);
        training_data::write(&teacher().unwrap(), 256, 7, &data.join("training.bin")).unwrap();
        let records = read_dir(&data, &TrainingDataConfig::new(4, 2)).unwrap();
        let champion = learn(OPTIONS, &data).expect("a champion");
        fs::remove_dir_all(data).expect("the folder goes");
        let left = [Way::Cut, Way::Average, Way::StandIn].map(|way| {
            let steps = prune(champion.structure(), &records, way).expect("steps");
            assert!(steps[0].error <= 0.0051, "{}", steps[0].error);
            let small = smallest(&steps);
            assert!(small.error <= LIMIT);
            hidden(&small.creature)
        });
        let [cut, average, stand_in] = left;
        // Training takes another way each time, so the numbers differ from run to run.
        assert!(stand_in <= average && average <= cut, "{left:?}");
        assert!(stand_in < cut && stand_in <= 12, "{left:?}");
    }
}
