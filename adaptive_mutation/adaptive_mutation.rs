//! # Adaptive mutation: a large network changes in other ways than a small one
//!
//! A small network has to grow before it can solve anything. In a large one there are so
//! many weights to get right that one more neuron hardly ever helps. So NEAT-AI looks at
//! the size of a network before it decides how to change it.
//!
//! 1. **Ask** NEAT-AI 100,000 times what it would change, for networks of several sizes.
//! 2. **Write the data.** The task is parity: is the number of ones among four bits even?
//! 3. **Evolve** for it with three settings of the rule, five times each, and watch how
//!    large the networks become.
//! 4. **Solve** it with NEAT-AI's own setting, and save the champion and the chart.
//!
//! Run it with `cargo run --release --example adaptive_mutation`.

use std::error::Error;
use std::fs;
use std::path::Path;

use neat_ai::evolve::events::{Generation, Happening, Note};
use neat_ai::evolve::{Judge, Outcome, Setup, evolve};
use neat_ai::mutation::{Choice, Mutations, Rules, name};
use neat_ai::neat_core::Creature;
use neat_ai::neat_core::first_creature::{Layer, Layers};
use neat_ai::neat_core::mutate::{MutationOperator, MutationOptions};
use neat_ai::options::{Host, Value, resolve};
use neat_ai::random::Numbers;
use neat_ai_examples::line_chart::{Line, LineChart};
use neat_ai_examples::run_chart::Size;
use neat_ai_examples::training_data;

/// How to evolve when comparing. Only a network without any error ends a run early.
/// `getting_started` and `intelligent_design` explain these options.
const COMPARING: &str = r#"{
    "populationSize": 50,
    "costOfGrowth": 0,
    "trainPerGen": 0,
    "targetError": 0,
    "iterations": 300,
    "timeoutMinutes": 5,
    "discoverySampleRate": -1
}"#;

/// How to evolve at the end. Training is on here, which is NEAT-AI's own choice too.
const SOLVING: &str = r#"{
    "populationSize": 50,
    "costOfGrowth": 0,
    "targetError": 0.01,
    "iterations": 700,
    "timeoutMinutes": 5,
    "discoverySampleRate": -1
}"#;

/// How many runs there are with each setting. Luck decides a single one.
const RUNS: u32 = 5;

/// How often to start again at the end. About a third of the runs get stuck with one
/// answer wrong, and a fresh start helps more than patience.
const TRIES: u32 = 10;

/// The settings of the rule. `medium` and `large` are numbers of neurons, with the inputs
/// and outputs among them.
const SETTINGS: [(&str, &str, &str); 3] = [
    (
        "NEAT-AI's own: 100 and 300",
        "#1f77b4",
        r#"{ "medium": 100, "large": 300 }"#,
    ),
    (
        "earlier: 6 and 12",
        "#ff7f0e",
        r#"{ "medium": 6, "large": 12 }"#,
    ),
    (
        "from the start: 1 and 2",
        "#2ca02c",
        r#"{ "medium": 1, "large": 2 }"#,
    ),
];

fn main() -> Result<(), Box<dyn Error>> {
    println!("🧬 Adaptive mutation: a large network changes in other ways\n");
    let folder = Path::new(".adaptive-mutation");

    // Step 1.
    println!("Of 100 changes to a network:");
    println!("  Neurons   Weights and biases   Something new   The rest");
    for neurons in [10, 50, 99, 150, 200, 250, 299, 300, 1000] {
        let Changes { numbers, growth } = changes(neurons, 100_000)?;
        let rest = 100.0 - numbers - growth;
        println!("  {neurons:>7}   {numbers:>18.1}   {growth:>13.1}   {rest:>8.1}");
    }

    // Step 2.
    let data = folder.join("data");
    write_parity(&data)?;

    // Step 3.
    println!("\n{RUNS} runs of 300 generations with each setting:");
    println!("  Setting                      Neurons at the end   Error");
    let mut lines = Vec::new();
    for (name, colour, sizes) in SETTINGS {
        let (neurons, error) = compare(sizes, RUNS, &data)?;
        let &(_, last) = neurons.last().ok_or("no generation was complete")?;
        println!("  {name:<27}  {last:>18.1}   {error:.3}");
        lines.push((name, colour, neurons));
    }
    let lines = lines.iter().map(|(name, colour, neurons)| Line {
        name,
        colour,
        points: neurons,
    });
    let chart = LineChart {
        title: "When networks stop growing",
        across: "generations",
        up: "neurons in a network, on average",
        lines: &lines.collect::<Vec<_>>(),
    };
    fs::write(folder.join("sizes.svg"), chart.svg()?)?;

    // Step 4.
    println!("\nSolving it with NEAT-AI's own setting:");
    let champion = solve(SOLVING, TRIES, &data)?;
    let size = Size::of(&champion);
    println!("  Right:     {} of 16", right(&champion)?);
    println!(
        "  Champion:  {} neurons, {} synapses",
        size.neurons, size.synapses
    );
    fs::write(folder.join("champion.json"), champion.to_json()?)?;
    println!("\nThe network and the chart are in {}.", folder.display());
    Ok(())
}

/// How many changes of 100 are of each kind.
struct Changes {
    /// Another weight or bias.
    numbers: f64,
    /// One more neuron or synapse.
    growth: f64,
}

/// What NEAT-AI would change in a network of so many `neurons`, asked `times` over.
fn changes(neurons: usize, times: usize) -> Result<Changes, Box<dyn Error>> {
    use MutationOperator::*;
    // Four inputs, one output, and the others between them.
    let hidden = Layer {
        neurons: neurons - 5,
        squash: None,
    };
    let layers = Layers {
        hidden: vec![hidden],
        output_squash: None,
    };
    let numbers = Numbers::new(Some(1));
    let mut random = || numbers.next();
    let network = Creature::with_layers(4, 1, &layers, &mut random)?;

    let options = resolve(&Value::Undefined, &Host::default(), &mut random)?.config;
    let mutations = Mutations::new(Rules {
        choice: Choice {
            operators: vec![
                AddNeuron,
                SubNeuron,
                AddConnection,
                SubConnection,
                ModifyWeight,
                ModifyBias,
                ModifySquash,
                SwapNeurons,
            ],
            feedback_loop: options.feedback_loop,
            skip_connection_rate: options.skip_connection_rate,
            sizes: options.adaptive_mutation_thresholds,
        },
        amount: times,
        focus: Vec::new(),
        focus_rate: 0.0,
        changes: MutationOptions::default(),
        squashes: options.squash_effectiveness,
        mcmc: options.mcmc,
    });
    let plan = mutations.plan(&network, true, false, &mut random)?;
    let share = |kinds: &[&str]| {
        let found = plan.iter().filter(|(kind, _)| kinds.contains(&name(*kind)));
        100.0 * found.count() as f64 / times as f64
    };
    Ok(Changes {
        numbers: share(&["MOD_WEIGHT", "MOD_BIAS"]),
        growth: share(&["ADD_NODE", "ADD_CONN"]),
    })
}

/// The sixteen questions, and 1 for those with an even number of ones.
fn parity() -> impl Iterator<Item = ([f32; 4], f32)> {
    (0..16_u8).map(|number| {
        let bits = [0, 1, 2, 3].map(|bit| f32::from(number >> bit & 1));
        (bits, f32::from(number.count_ones() % 2 == 0))
    })
}

/// Writes them as training data: each record is its inputs and then its answer.
fn write_parity(data: &Path) -> Result<(), Box<dyn Error>> {
    fs::create_dir_all(data)?;
    let numbers = parity().flat_map(|([a, b, c, d], answer)| [a, b, c, d, answer]);
    let bytes: Vec<u8> = numbers.flat_map(f32::to_le_bytes).collect();
    fs::write(data.join("parity.bin"), bytes)?;
    Ok(())
}

/// How many of the sixteen `network` gets right.
fn right(network: &Creature) -> Result<usize, Box<dyn Error>> {
    let mut right = 0;
    for (inputs, answer) in parity() {
        let said = network.activate(&inputs)?[0];
        right += usize::from((said >= 0.5) == (answer == 1.0));
    }
    Ok(right)
}

/// How large the networks were after each generation, and how wrong the champions.
type Comparison = (Vec<(usize, f64)>, f64);

/// Evolves `runs` times with one setting of the rule. Gives the mean size of the networks
/// after each generation, of the runs that got there, and the mean error of the champions.
fn compare(sizes: &str, runs: u32, data: &Path) -> Result<Comparison, Box<dyn Error>> {
    let rule = format!("{{ \"adaptiveMutationThresholds\": {sizes},");
    let options = COMPARING.replacen('{', &rule, 1);
    let mut sums: Vec<(f64, u32)> = Vec::new();
    let mut error = 0.0;
    for seed in 1..=runs {
        let (outcome, _) = run(&options, seed, data, |now| {
            let place = now.generation as usize;
            sums.resize(sums.len().max(place + 1), (0.0, 0));
            sums[place].0 += now.average_neurons;
            sums[place].1 += 1;
        })?;
        error += outcome.error;
    }
    let sizes = sums.iter().enumerate().skip(1);
    let sizes = sizes.map(|(generation, (sum, runs))| (generation, sum / f64::from(*runs)));
    Ok((sizes.collect(), error / f64::from(runs)))
}

/// Evolves until a run reaches the target, from another first network each time.
fn solve(options: &str, tries: u32, data: &Path) -> Result<Creature, Box<dyn Error>> {
    for seed in 1..=tries {
        let (outcome, champion) = run(options, seed, data, |_| ())?;
        let Outcome {
            error, generation, ..
        } = outcome;
        println!("  Try {seed}:     error {error:.4} after {generation} generations");
        if error <= 0.01 {
            return Ok(champion);
        }
    }
    Err(format!("none of {tries} tries solved it: please run it again").into())
}

/// Evolves a network for `data`, and calls `tell` after each generation.
fn run(
    options: &str,
    seed: u32,
    data: &Path,
    mut tell: impl FnMut(&Generation),
) -> Result<(Outcome, Creature), Box<dyn Error>> {
    // The answers are 0 or 1. With this cost the first network's are from 0 to 1 as well.
    let first = training_data::first_network(data, 4, 1, "BINARY_CROSS_ENTROPY", seed)?;
    let options = options.replacen('{', &format!("{{ \"seed\": {seed},"), 1);
    let setup = Setup::new(options.parse()?, Judge::Data(data.into()));
    let ended = evolve(setup, first, Vec::new(), |note| {
        if let Note::Event(event) = note
            && let Happening::GenerationComplete(now) = event.what
        {
            tell(&now);
        }
    })?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    Ok((ended.result?, Creature::clone(&champion)))
}

#[cfg(test)]
mod tests {
    use super::*;
    use neat_ai_examples::by_hand;

    /// An empty folder, for one test only.
    fn temp(name: &str) -> std::path::PathBuf {
        let name = format!("adaptive-mutation-{name}-{}", std::process::id());
        let folder = std::env::temp_dir().join(name);
        let _ = fs::remove_dir_all(&folder);
        folder
    }

    #[test]
    fn a_large_network_gets_nothing_new() {
        let small = changes(20, 20_000).expect("shares");
        assert!((78.0..84.0).contains(&small.numbers), "{}", small.numbers);
        assert!((5.0..8.0).contains(&small.growth), "{}", small.growth);

        // Halfway from 100 to 300 neurons, half of the change is made.
        let middle = changes(200, 20_000).expect("shares");
        assert!(middle.numbers > small.numbers + 3.0);
        assert!(middle.growth < small.growth - 1.0);

        let large = changes(300, 20_000).expect("shares");
        assert!(large.numbers > middle.numbers + 3.0);
        assert_eq!(large.growth, 0.0);
    }

    #[test]
    fn the_data_are_all_sixteen_questions() {
        let folder = temp("data");
        write_parity(&folder).expect("data");
        let bytes = fs::read(folder.join("parity.bin")).expect("a file");
        let _ = fs::remove_dir_all(&folder);
        let (numbers, rest) = bytes.as_chunks::<4>();
        assert!(rest.is_empty());
        let numbers: Vec<f32> = numbers.iter().map(|n| f32::from_le_bytes(*n)).collect();
        let records: Vec<&[f32]> = numbers.chunks(5).collect();
        assert_eq!(records.len(), 16);
        assert_eq!(records[0], [0.0, 0.0, 0.0, 0.0, 1.0]);
        assert_eq!(records[5], [1.0, 0.0, 1.0, 0.0, 1.0]);
        assert_eq!(records[14], [0.0, 1.0, 1.0, 1.0, 0.0]);
        let even = records.iter().filter(|record| record[4] == 1.0);
        assert_eq!(even.count(), 8);
    }

    #[test]
    fn right_counts_the_answers_on_the_right_side_of_a_half() {
        // For a sum of 0, 1, 2, 3 or 4, each neuron turns the line at one of 1, 2 and 3.
        let neurons = [
            ("hidden-0", "RELU", -1.0),
            ("hidden-1", "RELU", -2.0),
            ("hidden-2", "RELU", -3.0),
            ("output-0", "IDENTITY", 1.0),
        ];
        let inputs = ["input-0", "input-1", "input-2", "input-3"];
        let mut synapses = Vec::new();
        for input in inputs {
            synapses.push((input, "hidden-0", 1.0));
            synapses.push((input, "hidden-1", 1.0));
            synapses.push((input, "hidden-2", 1.0));
            synapses.push((input, "output-0", -1.0));
        }
        synapses.push(("hidden-0", "output-0", 2.0));
        synapses.push(("hidden-1", "output-0", -2.0));
        let almost = by_hand::network(4, &neurons, &synapses).expect("a network");
        synapses.push(("hidden-2", "output-0", 2.0));
        let whole = by_hand::network(4, &neurons, &synapses).expect("a network");
        // Without the last synapse, four ones give -1 in place of 1.
        assert_eq!(right(&almost).expect("answers"), 15);
        assert_eq!(right(&whole).expect("answers"), 16);
    }

    #[test]
    fn networks_stay_small_where_the_rule_starts_at_once() {
        let folder = temp("compare");
        write_parity(&folder).expect("data");
        let size = |(_, _, sizes)| {
            let (neurons, error) = compare(sizes, 1, &folder).expect("a run");
            assert!((0.0..0.3).contains(&error), "{error}");
            neurons.last().expect("a generation").1
        };
        let [usual, _, at_once] = SETTINGS;
        let (usual, at_once) = (size(usual), size(at_once));
        let _ = fs::remove_dir_all(&folder);
        assert!(usual > at_once + 2.0, "{usual} and {at_once}");
    }

    #[test]
    fn a_run_that_cannot_solve_it_says_so() {
        let folder = temp("solve");
        write_parity(&folder).expect("data");
        let options = SOLVING.replace("700", "2");
        let refused = solve(&options, 2, &folder).expect_err("two generations are too few");
        let _ = fs::remove_dir_all(&folder);
        assert!(refused.to_string().contains("none of 2 tries"));
    }
}
