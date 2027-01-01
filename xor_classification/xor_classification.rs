//! # XOR: data on disk, and learning a little more every time
//!
//! `getting_started` learns XOR and forgets it. This example learns the same four rows
//! the way larger problems are learned: the data is in a file, and what was learned is
//! kept, so that the next run carries on where the last one stopped.
//!
//! 1. **Write the data** to a file.
//! 2. **Start from the champion of the last run.** The first time there is none, and
//!    NEAT-AI makes a network that suits the data.
//! 3. **Evolve** until the error is at most a tenth of what it was.
//! 4. **Save** the champion, and draw two pictures: how the error fell from run to run,
//!    and what the network answers between the four rows.
//!
//! Run it with `cargo run --release --example xor_classification`, and then again.

mod boundary;

use std::error::Error;
use std::fs;
use std::path::Path;

use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::Creature;
use neat_ai_examples::line_chart::{Line, LineChart};
use neat_ai_examples::run_chart::Size;
use neat_ai_examples::training_data;

/// The four rows of XOR. Two inputs, and the answer to them: 1 when exactly one of the
/// inputs is 1.
const XOR: [([f32; 2], f32); 4] = [
    ([0.0, 0.0], 0.0),
    ([0.0, 1.0], 1.0),
    ([1.0, 0.0], 1.0),
    ([1.0, 1.0], 0.0),
];

/// The first run stops when the mean squared error is at most this.
const FIRST_TARGET: f64 = 0.05;

/// With an error as small as this there is nothing left to learn.
const PERFECT: f64 = 1e-6;

/// How to evolve. Each run has a seed of its own. `getting_started` and
/// `intelligent_design` explain these options.
fn options(run: usize, target_error: f64) -> String {
    format!(
        r#"{{
            "seed": {run},
            "populationSize": 50,
            "costOfGrowth": 0,
            "mutationRate": 0.6,
            "mutationAmount": 3,
            "trainPerGen": 0,
            "targetError": {target_error},
            "iterations": 2000,
            "timeoutMinutes": 5,
            "discoverySampleRate": -1
        }}"#
    )
}

/// After how many generations, over all runs, the error was what. The first entry is the
/// network that it all started with, and then there is one for every run.
type Progress = Vec<(usize, f64)>;

fn main() -> Result<(), Box<dyn Error>> {
    println!("🧠 XOR: learning a little more every time\n");
    let folder = Path::new(".xor-classification");
    let (champion, progress) = run(folder)?;

    for (run, step) in progress.windows(2).enumerate() {
        let [(before, _), (after, error)] = [step[0], step[1]];
        println!(
            "Run {}: {:>4} generations, error {error:.8}",
            run + 1,
            after - before
        );
    }
    let size = Size::of(&champion);
    println!(
        "\nThe champion has {} neurons and {} synapses. It answers:",
        size.neurons, size.synapses
    );
    for (inputs, answer) in XOR {
        let given = champion.activate(&inputs)?[0];
        let [a, b] = inputs;
        println!("  {a} XOR {b} = {answer}   it says {given:.3}");
    }
    println!(
        "\nThe champion and the pictures are in {}.",
        folder.display()
    );
    if is_perfect(&progress) {
        println!("There is nothing left to learn. Remove that folder to start again.");
    } else {
        println!("Run this again to learn more.");
    }
    Ok(())
}

/// One run of the example. Gives the champion and the progress so far.
fn run(folder: &Path) -> Result<(Creature, Progress), Box<dyn Error>> {
    // Step 1: each record is its inputs and then its answer, each a 32-bit number.
    let data = folder.join("data");
    fs::create_dir_all(&data)?;
    let numbers = XOR.iter().flat_map(|&([a, b], answer)| [a, b, answer]);
    let bytes: Vec<u8> = numbers.flat_map(f32::to_le_bytes).collect();
    fs::write(data.join("xor.bin"), bytes)?;

    // Step 2.
    let (champion_file, progress_file) =
        (folder.join("champion.json"), folder.join("progress.csv"));
    let (mut champion, mut progress) = if champion_file.exists() {
        let champion = Creature::from_json(&fs::read_to_string(&champion_file)?)?;
        (champion, read(&fs::read_to_string(&progress_file)?)?)
    } else {
        // The answers are 0 or 1. With this cost the network's are from 0 to 1 as well.
        let first = training_data::first_network(&data, 2, 1, "BINARY_CROSS_ENTROPY", 1)?;
        let start = (0, error(&first)?);
        (first, vec![start])
    };

    // Step 3.
    let (generations, last_error) = *progress.last().ok_or("progress.csv is empty")?;
    if !is_perfect(&progress) {
        let target = FIRST_TARGET.min(last_error / 10.0);
        let options = options(progress.len(), target);
        let setup = Setup::new(options.parse()?, Judge::Data(data));
        let ended = evolve(setup, champion, Vec::new(), |_| ())?;
        let outcome = ended.result?;
        let (best, _) = ended.best.ok_or("no generation was complete")?;
        champion = Creature::clone(&best);
        progress.push((generations + outcome.generation as usize, error(&champion)?));
    }

    // Step 4.
    fs::write(champion_file, champion.to_json()?)?;
    let lines = progress.iter().map(|(at, error)| format!("{at},{error}\n"));
    fs::write(
        progress_file,
        format!("{HEADER}\n{}", lines.collect::<String>()),
    )?;
    fs::write(folder.join("progress.svg"), chart(&progress)?)?;
    fs::write(folder.join("boundary.svg"), boundary::svg(&champion, &XOR)?)?;
    Ok((champion, progress))
}

/// The first line of `progress.csv`.
const HEADER: &str = "generations,error";

/// Reads `progress.csv`.
fn read(text: &str) -> Result<Progress, Box<dyn Error>> {
    let entry = |line: &str| -> Result<(usize, f64), Box<dyn Error>> {
        let (generations, error) = line.split_once(',').ok_or("progress.csv: no comma")?;
        Ok((generations.parse()?, error.parse()?))
    };
    text.lines().skip(1).map(entry).collect()
}

fn is_perfect(progress: &Progress) -> bool {
    progress.last().is_some_and(|&(_, error)| error <= PERFECT)
}

/// How the error fell. A log scale has no place for 0, so the line ends at a
/// thousandth of what counts as perfect.
fn chart(progress: &Progress) -> Result<String, Box<dyn Error>> {
    let points = progress
        .iter()
        .map(|&(at, error)| (at, error.max(PERFECT / 1000.0)));
    let points: Vec<_> = points.collect();
    let chart = LineChart {
        title: "XOR: how the error fell from run to run",
        across: "generations, over all runs",
        up: "error of the champion",
        lines: &[Line {
            name: "champion",
            colour: "#1f77b4",
            points: &points,
        }],
    };
    chart.svg()
}

/// The mean squared error of `creature`'s answers.
fn error(creature: &Creature) -> Result<f64, Box<dyn Error>> {
    let mut sum = 0.0;
    for (inputs, answer) in XOR {
        sum += f64::from(creature.activate(&inputs)?[0] - answer).powi(2);
    }
    Ok(sum / XOR.len() as f64)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_run_carries_on_from_the_last_one() {
        let folder = format!("xor-classification-{}", std::process::id());
        let folder = std::env::temp_dir().join(folder);
        let mut before = Vec::new();
        for runs in 1..=3 {
            let (champion, progress) = run(&folder).expect("a run");
            assert_eq!(progress.len(), runs + 1);
            assert!(progress.starts_with(&before), "{progress:?}");
            let error = error(&champion).expect("an error");
            let (_, last) = progress[runs];
            assert_eq!(error, last);
            let (_, start) = progress[runs - 1];
            assert!(error <= FIRST_TARGET.min(start / 10.0), "{progress:?}");
            for (inputs, answer) in XOR {
                let given = champion.activate(&inputs).expect("an answer")[0];
                assert_eq!(given >= 0.5, answer == 1.0, "{inputs:?} {given}");
            }
            before = progress;
        }
        for name in ["progress.svg", "boundary.svg"] {
            assert!(folder.join(name).exists(), "{name}");
        }

        // With nothing left to learn, a run only draws the pictures again.
        let perfect = format!("{HEADER}\n0,0.25\n9,0\n");
        fs::write(folder.join("progress.csv"), &perfect).expect("a file");
        let (_, progress) = run(&folder).expect("a run");
        assert_eq!(progress, [(0, 0.25), (9, 0.0)]);
        let kept = fs::read_to_string(folder.join("progress.csv")).expect("a file");
        fs::remove_dir_all(folder).expect("the folder goes");
        assert_eq!(kept, perfect);
    }
}
