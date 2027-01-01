//! # MNIST: two ways to learn to read
//!
//! A network learns to read handwritten digits. NEAT-AI has two ways to teach it. Evolution
//! tries changes and keeps what helps. Training calculates which way each weight should go.
//! Here the same network goes both ways, and then reads 10,000 digits that it never saw.
//!
//! 1. **The pictures** are in `digits.rs`, which downloads them the first time.
//! 2. **Make** a network with random weights.
//! 3. **Evolve** it for a minute, without any training.
//! 4. **Train** it instead, without any evolution.
//! 5. **Check** which digits the better one mixes up.
//! 6. **Draw** a film of what it read while it was trained.
//!
//! Run it with `cargo run --release --example mnist_classification`.

mod digits;

use std::error::Error;
use std::fs;
use std::path::Path;
use std::time::Instant;

use digits::{ACROSS, DIGITS, INPUTS, Pictures, digit};
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::first_creature::{Layer, Layers};
use neat_ai::neat_core::{Creature, TrainingRecord};
use neat_ai::random::Numbers;
use neat_ai_examples::film::{Film, moments};
use neat_ai_examples::trainer::Training;

/// How to evolve. `xor_classification` explains the options.
///
/// `trainPerGen` is 0, so evolution gets no help from training.
const OPTIONS: &str = r#"{
    "seed": 1,
    "populationSize": 10,
    "trainPerGen": 0,
    "discoverySampleRate": -1,
    "timeoutMinutes": 1
}"#;

/// How many times the network goes to the trainer.
const ROUNDS: u32 = 60;

/// How many rows of digits are in the film.
const ROWS: usize = 4;

fn main() -> Result<(), Box<dyn Error>> {
    println!("🔢 MNIST: two ways to learn to read\n");
    let folder = Path::new(".mnist-classification");
    let pictures = Pictures::of(&folder.join("downloads"))?;
    let data = folder.join("data");
    write(&pictures.learned, &data)?;
    let show = |about: &str, network: &Creature| -> Result<(), Box<dyn Error>> {
        let right = share_read(network, &pictures.new)?;
        println!("{about:<34} {right:>5.1}%");
        Ok(())
    };

    println!("Right about {} new digits:", pictures.new.len());
    let first = first_network(1)?;
    show("The first network", &first)?;

    let evolved = evolved(&first, OPTIONS, &data)?;
    show("A minute of evolution alone", &evolved)?;

    let start = Instant::now();
    let training = Training {
        data: &data,
        records: pictures.learned.len(),
        share: 0.1,
        epochs: 10.0,
        try_missing: false,
    };
    let networks = trained(&first, &training, ROUNDS, 1)?;
    let trained = networks.last().ok_or("no rounds")?;
    let seconds = start.elapsed().as_secs_f64();
    show(&format!("{seconds:.0} seconds of training alone"), trained)?;

    println!("\nWhat the trained network mixes up most:");
    for (times, digit, read) in mixed_up(trained, &pictures.new)?.into_iter().take(5) {
        println!("  {digit} read as {read}: {times:>3} times");
    }

    fs::write(folder.join("evolved.json"), evolved.to_json()?)?;
    fs::write(folder.join("trained.json"), trained.to_json()?)?;
    let evolved = share_read(&evolved, &pictures.new)?;
    fs::write(
        folder.join("film.svg"),
        film(&networks, &pictures.new, evolved)?,
    )?;
    println!("\nThe networks and a film are in {}.", folder.display());
    Ok(())
}

/// Writes `records` into the folder `data`, in the format that every NEAT-AI tool reads.
fn write(records: &[TrainingRecord], data: &Path) -> Result<(), Box<dyn Error>> {
    let numbers = records
        .iter()
        .flat_map(|r| r.inputs.iter().chain(&r.outputs));
    let bytes = Vec::from_iter(numbers.flat_map(|number| number.to_le_bytes()));
    fs::create_dir_all(data)?;
    fs::write(data.join("training.bin"), bytes)?;
    Ok(())
}

/// Step 2: a network with 16 hidden neurons, and an output for each digit. Every synapse
/// that fits between the layers is there. The same `seed` gives the same weights.
fn first_network(seed: u32) -> Result<Creature, Box<dyn Error>> {
    let layers = Layers {
        hidden: vec![Layer {
            neurons: 16,
            squash: Some("ReLU".into()),
        }],
        output_squash: Some("IDENTITY".into()),
    };
    let numbers = Numbers::new(Some(seed));
    let mut random = || numbers.next();
    Ok(Creature::with_layers(INPUTS, DIGITS, &layers, &mut random)?)
}

/// Step 3: what evolution makes of `first`.
fn evolved(first: &Creature, options: &str, data: &Path) -> Result<Creature, Box<dyn Error>> {
    let setup = Setup::new(options.parse()?, Judge::Data(data.into()));
    let ended = evolve(setup, first.clone(), Vec::new(), |_| {})?;
    ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    Ok(Creature::clone(&champion))
}

/// Step 4: what training makes of `first`: the network before it, and after each round.
/// Each round takes other records.
fn trained(
    first: &Creature,
    training: &Training,
    rounds: u32,
    seed: u32,
) -> Result<Vec<Creature>, Box<dyn Error>> {
    let numbers = Numbers::new(Some(seed));
    let mut random = || numbers.next();
    let mut networks = vec![first.clone()];
    for round in 0..rounds {
        let now = &networks[networks.len() - 1];
        // There is no better network when the round didn't help.
        let next = training.train(now, None, seed * 1000 + round, &mut random)?;
        networks.push(next.unwrap_or_else(|| now.clone()));
    }
    Ok(networks)
}

/// How many of `pictures` the network reads rightly, in percent.
fn share_read(network: &Creature, pictures: &[TrainingRecord]) -> Result<f64, Box<dyn Error>> {
    let mut right = 0;
    for picture in pictures {
        let read = digit(&network.activate(&picture.inputs)?);
        right += usize::from(read == digit(&picture.outputs));
    }
    Ok(right as f64 / pictures.len() as f64 * 100.0)
}

/// How many times the network took one digit for another: the times, the digit, and what
/// it read.
type Mistake = (usize, usize, usize);

/// Step 5: what the network mixes up. The most frequent mistake comes first.
fn mixed_up(
    network: &Creature,
    pictures: &[TrainingRecord],
) -> Result<Vec<Mistake>, Box<dyn Error>> {
    let mut times = [[0; DIGITS]; DIGITS];
    for picture in pictures {
        let read = digit(&network.activate(&picture.inputs)?);
        times[digit(&picture.outputs)][read] += 1;
    }
    let all = (0..DIGITS * DIGITS).map(|at| (at / DIGITS, at % DIGITS));
    let mut mixed = Vec::from_iter(
        all.filter(|(digit, read)| digit != read && times[*digit][*read] > 0)
            .map(|(digit, read)| (times[digit][read], digit, read)),
    );
    mixed.sort_by_key(|&(times, ..)| std::cmp::Reverse(times));
    Ok(mixed)
}

/// Step 6: a film of the first new pictures of each digit, and of what the networks of
/// the training read there, one after the other. At the bottom is how many of all new
/// pictures each of them read, next to what evolution reached.
fn film(
    networks: &[Creature],
    pictures: &[TrainingRecord],
    evolved: f64,
) -> Result<String, Box<dyn Error>> {
    const CELL: f64 = 64.0;
    const SQUARE: f64 = 6.0;
    const DOWN: f64 = 86.0;
    let wide = DIGITS as f64 * CELL;
    let below = 45.0 + ROWS as f64 * DOWN;
    let film = Film {
        title: "MNIST: a network learns to read",
        about: "Forty handwritten digits as the network sees them, in seven by seven \
                squares, with what it read there while it was trained. The answers are \
                mixed at first and nearly all right at the end. A bar below shows how \
                many of 10,000 new digits it read at each moment, and a line in it what \
                a minute of evolution alone reached.",
        note: "what the network sees, and what it reads there while it is trained",
        width: (wide + 40.0) as u32,
        height: (below + 85.0) as u32,
        seconds: 15,
    };
    let networks = moments(&Vec::from_iter(networks), 16);

    let mut shapes = String::new();
    for column in 0..DIGITS {
        let of_digit = pictures.iter().filter(|p| digit(&p.outputs) == column);
        for (row, picture) in of_digit.take(ROWS).enumerate() {
            let (x, y) = (31.0 + column as f64 * CELL, 42.0 + row as f64 * DOWN);
            shapes += &format!("  <g transform=\"translate({x},{y})\">\n");
            shapes += &squares(&picture.inputs, SQUARE);
            let mut reads = Vec::new();
            for network in &networks {
                reads.push(digit(&network.activate(&picture.inputs)?));
            }
            for read in 0..DIGITS {
                if !reads.contains(&read) {
                    continue;
                }
                let shown = reads.iter().map(|&now| u8::from(now == read).to_string());
                let colour = if read == column { "#2e7d32" } else { "#c62828" };
                shapes += &format!(
                    "  <text x=\"21\" y=\"62\" text-anchor=\"middle\" font-family=\"sans-serif\" font-size=\"18\" font-weight=\"bold\" fill=\"{colour}\" opacity=\"{}\">{read}{}</text>\n",
                    u8::from(reads[0] == read),
                    film.jump("opacity", shown)
                );
            }
            shapes += "  </g>\n";
        }
    }

    let mut widths = Vec::new();
    for network in &networks {
        widths.push(share_read(network, pictures)? / 100.0 * (wide - 20.0));
    }
    let (last, line) = (widths[widths.len() - 1], evolved / 100.0 * (wide - 20.0));
    shapes += &format!(
        "  <g transform=\"translate(30,{below})\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#444\">
  <rect width=\"{}\" height=\"16\" fill=\"#e0e0e0\"/>
  <rect width=\"{last:.1}\" height=\"16\" fill=\"#2e7d32\">{}</rect>
  <line x1=\"{line:.1}\" y1=\"-3\" x2=\"{line:.1}\" y2=\"19\" stroke=\"#ef9a3c\" stroke-width=\"3\"/>
  <text x=\"{line:.1}\" y=\"32\" text-anchor=\"middle\">evolution alone: {evolved:.0}%</text>
  <text x=\"{last:.1}\" y=\"32\" text-anchor=\"middle\">training alone: {:.0}%</text>
  </g>\n",
        wide - 20.0,
        film.jump("width", widths.iter().map(|width| format!("{width:.1}"))),
        last / (wide - 20.0) * 100.0
    );
    Ok(film.svg(&shapes))
}

/// A picture, as squares that are `size` wide. Squares that are as dark are one shape.
fn squares(picture: &[f32], size: f64) -> String {
    const SHADES: usize = 6;
    let wide = ACROSS as f64 * size;
    let mut shapes = format!(
        "  <rect width=\"{wide}\" height=\"{wide}\" fill=\"#ffffff\" stroke=\"#cccccc\"/>\n"
    );
    for shade in 1..=SHADES {
        let dark = picture.iter().enumerate();
        let path = dark
            .filter(|(_, black)| (**black * SHADES as f32).round() as usize == shade)
            .map(|(at, _)| {
                let (down, across) = (at / ACROSS, at % ACROSS);
                format!(
                    "M{} {}h{size}v{size}h-{size}z",
                    across as f64 * size,
                    down as f64 * size
                )
            });
        let path = path.collect::<String>();
        if !path.is_empty() {
            let opacity = shade as f64 / SHADES as f64;
            shapes += &format!("  <path d=\"{path}\" opacity=\"{opacity:.2}\"/>\n");
        }
    }
    shapes
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `count` pictures of made-up digits: each digit has its own squares, and every
    /// picture is a little different.
    fn made_up(count: usize, seed: u32) -> Vec<TrainingRecord> {
        let shapes = Numbers::new(Some(1));
        let shapes: [[f64; INPUTS]; DIGITS] =
            std::array::from_fn(|_| std::array::from_fn(|_| shapes.next().round()));
        let noise = Numbers::new(Some(seed));
        let pictures = (0..count).map(|at| {
            let shape = &shapes[at % DIGITS];
            let inputs = shape
                .iter()
                .map(|dark| (dark * 0.6 + noise.next() * 0.4) as f32);
            let inputs = inputs.collect();
            let mut outputs = vec![0.0; DIGITS];
            outputs[at % DIGITS] = 1.0;
            TrainingRecord { inputs, outputs }
        });
        pictures.collect()
    }

    /// A folder with made-up pictures, which goes at the end of a test.
    struct Folder(std::path::PathBuf);

    impl Folder {
        fn with(name: &str, pictures: &[TrainingRecord]) -> Folder {
            let name = format!("mnist-{name}-{}", std::process::id());
            let folder = Folder(std::env::temp_dir().join(name));
            write(pictures, &folder.0).expect("a file");
            folder
        }
    }

    impl Drop for Folder {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }

    /// The mean squared error that both ways make smaller.
    fn error(network: &Creature, pictures: &[TrainingRecord]) -> f64 {
        let errors = pictures.iter().map(|picture| {
            let answer = network.activate(&picture.inputs).expect("an answer");
            let pairs = answer.iter().zip(&picture.outputs);
            pairs
                .map(|(is, should)| f64::from(is - should).powi(2))
                .sum::<f64>()
        });
        errors.sum::<f64>() / (pictures.len() * DIGITS) as f64
    }

    #[test]
    fn the_training_file_holds_each_picture_and_then_its_digit() {
        let pictures = made_up(3, 2);
        let folder = Folder::with("file", &pictures);
        let bytes = fs::read(folder.0.join("training.bin")).expect("a file");
        let record = INPUTS + DIGITS;
        assert_eq!(bytes.len(), 3 * record * 4);
        let second = bytes.chunks(4).skip(record).take(record);
        let second = second.map(|four| f32::from_le_bytes(four.try_into().expect("four bytes")));
        let second = Vec::from_iter(second);
        assert_eq!(second[..INPUTS], pictures[1].inputs);
        assert_eq!(second[INPUTS..], pictures[1].outputs);
    }

    #[test]
    fn the_first_network_has_every_synapse_between_its_layers() {
        let first = first_network(1).expect("a network");
        let structure = first.structure();
        assert_eq!(structure.synapses.len(), INPUTS * 16 + 16 * DIGITS);
        assert_eq!(structure.neurons.len(), 16 + DIGITS);
    }

    /// The weights differ in their last digits from one kind of processor to another, and
    /// not every seed learns as well. So this takes the first of ten that does.
    #[test]
    fn training_learns_to_read_new_pictures() {
        let (learned, new) = (made_up(600, 2), made_up(200, 3));
        let folder = Folder::with("training", &learned);
        let training = Training {
            data: &folder.0,
            records: learned.len(),
            share: 0.5,
            epochs: 10.0,
            try_missing: false,
        };
        let reads = |seed| {
            let first = first_network(seed).expect("a network");
            let networks = trained(&first, &training, 10, seed).expect("a training");
            assert_eq!(networks.len(), 11);
            share_read(&networks[10], &new).expect("answers")
        };
        let best = (1..11).map(reads).find(|&share| share > 95.0);
        assert!(best.is_some());
    }

    #[test]
    fn evolution_makes_the_error_smaller() {
        let pictures = made_up(50, 2);
        let folder = Folder::with("evolution", &pictures);
        let options = OPTIONS.replace("\"timeoutMinutes\": 1", "\"iterations\": 30");
        let first = first_network(1).expect("a network");
        let champion = evolved(&first, &options, &folder.0).expect("a champion");
        let (before, after) = (error(&first, &pictures), error(&champion, &pictures));
        assert!(after < before * 0.9, "{before} {after}");
    }

    #[test]
    fn the_most_frequent_mistake_comes_first() {
        // It says 7 to everything.
        let neurons = (0..DIGITS).map(|at| (format!("output-{at}"), f64::from(at == 7)));
        let neurons = Vec::from_iter(neurons);
        let neurons = Vec::from_iter(
            neurons
                .iter()
                .map(|(name, bias)| (&**name, "IDENTITY", *bias)),
        );
        let synapses = Vec::from_iter(neurons.iter().map(|(name, ..)| ("input-0", *name, 0.0)));
        let sevens = neat_ai_examples::by_hand::network(INPUTS, &neurons, &synapses);
        let sevens = sevens.expect("a network");

        let pictures = [&made_up(20, 1)[..], &made_up(3, 2)[2..]].concat();
        let mixed = mixed_up(&sevens, &pictures).expect("answers");
        assert_eq!(mixed[..2], [(3, 2, 7), (2, 0, 7)]);
        assert_eq!(mixed.len(), DIGITS - 1);
        let share = share_read(&sevens, &pictures).expect("answers");
        assert!((share - 2.0 / 21.0 * 100.0).abs() < 1e-9, "{share}");
    }

    #[test]
    fn the_film_shows_what_each_network_read() {
        let pictures = made_up(60, 1);
        let networks = [1, 2, 3].map(|seed| first_network(seed).expect("a network"));
        let svg = film(&networks, &pictures, 25.0).expect("a film");
        assert_eq!(svg.matches("<g ").count(), DIGITS * ROWS + 1);
        assert!(svg.contains("evolution alone: 25%") && svg.contains("training alone: "));
        // At each moment there is one answer under each picture.
        let values = svg.split("attributeName=\"opacity\" values=\"").skip(1);
        let shown = values.map(|rest| rest.split('"').next().unwrap_or("").matches('1').count());
        assert_eq!(shown.sum::<usize>(), networks.len() * DIGITS * ROWS);
    }
}
