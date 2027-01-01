//! # MCMC acceptance: when to keep a change for the worse
//!
//! A search that only ever takes steps up gets stuck on the first hill. One that takes
//! every step only wanders. The Metropolis-Hastings rule is the middle way: it always
//! takes a step up, and takes a step down by chance, less often the further down it
//! goes. A number called the temperature says how daring it is. MCMC is short for
//! Markov chain Monte Carlo, the family of methods that the rule comes from.
//!
//! 1. **Walk.** A walk over a hill in ten dimensions, written out here in full. After
//!    every step it changes its temperature a little, until it takes 23.4% of its
//!    steps. That share is known to explore such a hill the fastest.
//! 2. **Write the data.** A network made by hand, the teacher, answers 256 random
//!    questions.
//! 3. **Evolve** a network for the same data, with NEAT-AI's own version of the rule
//!    turned on. It judges each change of weights and biases by how large they get.
//! 4. **Save** the champion and two charts.
//!
//! Run it with `cargo run --release --example mcmc_acceptance`.

use std::error::Error;
use std::f64::consts::TAU;
use std::fs;
use std::ops::Range;
use std::path::Path;
use std::time::Instant;

use neat_ai::evolve::events::{Happening, Note};
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::Creature;
use neat_ai::random::Numbers;
use neat_ai_examples::run_chart::{RunChart, Size};
use neat_ai_examples::{by_hand, training_data};

mod chart;

/// The share of its steps that the walk should take. For a walk in many dimensions it
/// explores the fastest (Roberts, Gelman and Gilks, 1997).
const TARGET: f64 = 0.234;

/// How many steps the walk tries.
const STEPS: usize = 4000;

/// How to evolve. `mcmc` turns the rule on. `getting_started` and `intelligent_design`
/// explain the other options.
const OPTIONS: &str = r#"{
    "seed": 5,
    "populationSize": 24,
    "trainPerGen": 0,
    "costOfGrowth": 0,
    "mutationRate": 0.6,
    "mutationAmount": 3,
    "mcmc": {
        "enabled": true,
        "initialTemperature": 0.05,
        "minTemperature": 0.00001,
        "adjustmentRate": 0.05
    },
    "targetError": 0.02,
    "iterations": 30000,
    "timeoutMinutes": 5,
    "discoverySampleRate": -1
}"#;

/// The same stop conditions, for the chart.
const TARGET_ERROR: f64 = 0.02;
const TIMEOUT_MINUTES: u64 = 5;

fn main() -> Result<(), Box<dyn Error>> {
    println!("🌡️ MCMC acceptance: when to keep a change for the worse\n");
    let folder = Path::new(".mcmc-acceptance");
    fs::create_dir_all(folder)?;

    println!("Walking over a hill...");
    let walk = walk(12_345, STEPS);
    fs::write(folder.join("walk.svg"), chart::svg(&walk)?)?;
    for (from, to) in [(0, 200), (200, 1000), (STEPS / 2, STEPS)] {
        println!(
            "  Steps {:>4} to {to:>4}: it took {:>4.1}% of them",
            from + 1,
            100.0 * walk.share(from..to)
        );
    }

    println!("\nEvolving a network...");
    let run = learn(OPTIONS, folder)?;
    println!("  Generations:  {}", run.chart.generations);
    println!("  Error:        {:.4}", run.chart.error);
    if run.chart.error > TARGET_ERROR {
        println!("  The time was up before the error was down to {TARGET_ERROR}.");
    }
    let part = run.kept.len().min(50);
    let (first, last) = (&run.kept[..part], &run.kept[run.kept.len() - part..]);
    if let (Some(first), Some(last)) = (share(first), share(last)) {
        println!("  Changes of weights and biases that it kept");
        println!("    In the first {part} generations: {first:.0}%");
        println!("    In the last {part} generations:  {last:.0}%");
    } else {
        println!("  It kept every change, because the rule is turned off.");
    }
    println!("\nThe network and the charts are in {}.", folder.display());
    Ok(())
}

/// What a walk did at each step.
struct Walk {
    /// Whether it took the step.
    taken: Vec<bool>,
    /// The temperature when it decided.
    temperatures: Vec<f64>,
}

impl Walk {
    /// The share of these `steps` that it took.
    fn share(&self, steps: Range<usize>) -> f64 {
        let steps = &self.taken[steps];
        let taken = steps.iter().filter(|&&is_taken| is_taken).count();
        taken as f64 / steps.len() as f64
    }
}

/// Step 1: tries `steps` steps over a hill in ten dimensions, whose top is at zero.
fn walk(seed: u32, steps: usize) -> Walk {
    let numbers = Numbers::new(Some(seed));
    let height = |place: &[f64]| -place.iter().map(|x| x * x).sum::<f64>();
    let mut place = [0.0; 10].map(|_| bell(&numbers) * 1.5);
    let mut temperature = 0.01;
    let mut walk = Walk {
        taken: Vec::new(),
        temperatures: Vec::new(),
    };
    for _ in 0..steps {
        let next = place.map(|x| x + bell(&numbers) * 0.5);
        let gain = height(&next) - height(&place);
        // The rule.
        let is_taken = gain >= 0.0 || numbers.next() < (gain / temperature).exp();
        if is_taken {
            place = next;
        }
        walk.taken.push(is_taken);
        walk.temperatures.push(temperature);
        // Cooler after a step that it took, warmer after one that it didn't. The two
        // balance when the share is the target.
        temperature *= if is_taken {
            1.0 - 0.05 * (1.0 - TARGET)
        } else {
            1.0 + 0.05 * TARGET
        };
    }
    walk
}

/// A random number from the bell curve: around 0, and seldom far from it.
fn bell(numbers: &Numbers) -> f64 {
    let far = (-2.0 * numbers.next().max(1e-12).ln()).sqrt();
    far * (TAU * numbers.next()).cos()
}

/// What a run came to.
struct Run {
    chart: RunChart<'static>,
    /// How many changes of weights and biases each generation tried, and how many it
    /// kept.
    kept: Vec<(u32, u32)>,
}

/// Steps 2 to 4, in `folder`.
fn learn(options: &str, folder: &Path) -> Result<Run, Box<dyn Error>> {
    // Step 2: the data.
    let data = folder.join("data");
    training_data::write(&teacher()?, 256, 21_521_521, &data.join("training.bin"))?;

    // Step 3: evolution, from a network without hidden neurons.
    let numbers = Numbers::new(Some(7));
    let first = Creature::new(3, 1, &mut || numbers.next())?;
    let setup = Setup::new(options.parse()?, Judge::Data(data));
    let mut kept = Vec::new();
    let start = Instant::now();
    let ended = evolve(setup, first.clone(), Vec::new(), |note| {
        if let Note::Event(event) = note
            && let Happening::GenerationComplete(generation) = event.what
        {
            let chance = generation.mutation_operators.mcmc;
            kept.push((chance.proposed, chance.accepted));
        }
    })?;
    let time = start.elapsed();

    // Step 4: what it came to.
    let outcome = ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    fs::write(folder.join("champion.json"), champion.to_json()?)?;
    let chart = RunChart {
        title: "MCMC Acceptance: one run",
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
    Ok(Run { chart, kept })
}

/// The share of the changes that these `generations` kept, in percent. `None` when none
/// was put to the rule.
fn share(generations: &[(u32, u32)]) -> Option<f64> {
    let sum = |(tried, kept), &(t, k): &(u32, u32)| (tried + t, kept + k);
    let (tried, kept) = generations.iter().fold((0, 0), sum);
    (tried > 0).then(|| 100.0 * f64::from(kept) / f64::from(tried))
}

/// The network that answers the questions.
fn teacher() -> Result<Creature, Box<dyn Error>> {
    let neurons = [
        ("hidden-0", "TANH", 0.6),
        ("hidden-1", "LOGISTIC", -0.4),
        ("hidden-2", "TANH", 0.2),
        ("output-0", "LOGISTIC", 0.0),
    ];
    let synapses = [
        ("input-0", "hidden-0", 3.0),
        ("input-1", "hidden-0", -2.4),
        ("input-1", "hidden-1", 3.5),
        ("input-2", "hidden-1", 1.8),
        ("input-0", "hidden-2", -2.5),
        ("input-2", "hidden-2", 2.2),
        ("hidden-0", "output-0", 3.2),
        ("hidden-1", "output-0", -2.7),
        ("hidden-2", "output-0", 2.8),
    ];
    by_hand::network(3, &neurons, &synapses)
}

#[cfg(test)]
mod tests {
    use super::*;
    use neat_ai_examples::seeds::seeds;

    fn temp(name: &str) -> std::path::PathBuf {
        let folder = format!("mcmc-acceptance-{name}-{}", std::process::id());
        std::env::temp_dir().join(folder)
    }

    #[test]
    fn the_walk_finds_the_share_to_take() {
        let walk = walk(12_345, STEPS);
        assert_eq!((walk.taken.len(), walk.temperatures.len()), (STEPS, STEPS));
        // It starts too cold, and hardly moves.
        assert!(walk.share(0..200) < 0.15, "{}", walk.share(0..200));
        let late = walk.share(STEPS / 2..STEPS);
        assert!((late - TARGET).abs() < 0.02, "{late}");
    }

    #[test]
    fn the_same_seed_gives_the_same_walk() {
        let [once, again, other] = [1, 1, 2].map(|seed| walk(seed, 300));
        assert_eq!(once.taken, again.taken);
        assert_eq!(once.temperatures, again.temperatures);
        assert_ne!(once.taken, other.taken);
    }

    #[test]
    fn evolution_learns_the_data_and_gets_choosy() {
        let folder = temp("learn");
        let mut runs = seeds(OPTIONS).map(|it| learn(&it, &folder).expect("a champion"));
        // A short run stays warm.
        let run = runs
            .find(|run| run.chart.error <= TARGET_ERROR && run.kept.len() >= 200)
            .expect("a run that cools");
        let champion = fs::read_to_string(folder.join("champion.json")).expect("a file");
        let champion = Creature::from_json(&champion).expect("a creature");
        assert!(folder.join("evolution_summary.svg").exists());
        fs::remove_dir_all(folder).expect("the folder goes");

        assert_eq!(run.chart.champion, Size::of(&champion));
        assert_eq!(run.kept.len(), run.chart.generations as usize);
        let first = share(&run.kept[..50]).expect("changes");
        let last = share(&run.kept[run.kept.len() - 50..]).expect("changes");
        assert!(first > 95.0 && last < 95.0, "{first} {last}");
    }

    #[test]
    fn without_the_rule_no_change_is_put_to_it() {
        let folder = temp("off");
        let options = OPTIONS
            .replace("\"enabled\": true", "\"enabled\": false")
            .replace("\"iterations\": 30000", "\"iterations\": 5");
        let run = learn(&options, &folder).expect("a champion");
        fs::remove_dir_all(folder).expect("the folder goes");
        assert_eq!(run.kept.len(), 5);
        assert_eq!(share(&run.kept), None);
    }

    #[test]
    fn the_chart_names_the_real_stop_conditions() {
        assert!(OPTIONS.contains(&format!("\"targetError\": {TARGET_ERROR},")));
        assert!(OPTIONS.contains(&format!("\"timeoutMinutes\": {TIMEOUT_MINUTES},")));
    }
}
