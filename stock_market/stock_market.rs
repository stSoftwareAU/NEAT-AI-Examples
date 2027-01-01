//! # Stock Market: it looks good, but is it?
//!
//! Will the next month on the stock market be a good one? This network is right far more
//! often than a coin would be, and on months that it never saw. Before you believe such a
//! result, ask the same network about a market where there is nothing to find.
//!
//! 1. **The markets** are in `market.rs`: a real one, and ones that chance alone moves.
//! 2. **Evolve** a network on the first 70% of the months of the real market.
//! 3. **Check** it on the later months.
//! 4. **Doubt** it: ask it about markets of chance. There it is right as often, as long as
//!    a month's price is the average of its days. So the average is what it found.
//! 5. **Ask** it which months it goes by.
//! 6. **Draw** a film of a market of chance, where you can see what averages do.
//!
//! Run it with `cargo run --release --example stock_market`.

mod market;

use std::error::Error;
use std::fs;
use std::path::Path;

use market::{DAYS, INPUTS, Questions, averages, by_chance, ends, real};
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::{Creature, TrainingRecord};
use neat_ai_examples::film::Film;
use neat_ai_examples::training_data;

/// How to evolve. `xor_classification` explains the options.
///
/// Nobody knows how good a forecast can get, so there is no target. It is over after so
/// many generations. Without training, the same seed gives the same network each time.
const OPTIONS: &str = r#"{
    "seed": 1,
    "populationSize": 50,
    "mutationRate": 0.8,
    "trainPerGen": 0,
    "discoverySampleRate": -1,
    "iterations": 60,
    "timeoutMinutes": 5
}"#;

/// So many markets of chance are asked about.
const MARKETS: u32 = 20;

/// The market in the film. It was picked because its 24 months show what most months do:
/// its averages have 13 months of 22 that are as the one before them, and its last days 11.
const FILM: u32 = 38;

fn main() -> Result<(), Box<dyn Error>> {
    println!("📈 Stock Market: it looks good, but is it?\n");
    let folder = Path::new(".stock-market");
    let prices = real()?;
    let questions = Questions::about(&prices);
    let champion = learn(1, OPTIONS, &questions.learned, &folder.join("data"))?;

    println!("Will the next month be better than usual?     right      of months");
    let show = |about: &str, [right, all]: [usize; 2]| {
        println!("{about:<44} {:>5.1}% {all:>14}", share([right, all]));
    };
    show(
        "The months it learned from",
        right(&champion, &questions.learned)?,
    );
    show("The later months", right(&champion, &questions.later)?);
    println!("Without any network, in the later months");
    show(
        "Say that it's the same again",
        the_same_again(&questions.later),
    );
    show("Always say yes", always_yes(&questions.later));

    println!("\nThe same network, asked about {MARKETS} markets of chance");
    let [of_averages, of_ends] = on_chance(&champion, prices.len())?;
    show("A month's price is the average of its days", of_averages);
    show("A month's price is that of its last day", of_ends);

    println!("\nWhich months does it go by?");
    for (ago, pull) in pulls(&champion)?.into_iter().enumerate() {
        println!(
            "{:>2} months ago: {pull:+.2} {}",
            ago + 1,
            "▒".repeat((pull.abs() * 100.0).round() as usize)
        );
    }

    fs::write(folder.join("champion.json"), champion.to_json()?)?;
    fs::write(folder.join("film.svg"), film(&by_chance(24, FILM)))?;
    println!(
        "\nThe champion and a film of a market of chance are in {}.",
        folder.display()
    );
    Ok(())
}

/// Step 2: evolves a network that answers the questions in `lessons`.
fn learn(
    seed: u32,
    options: &str,
    lessons: &[TrainingRecord],
    data: &Path,
) -> Result<Creature, Box<dyn Error>> {
    fs::create_dir_all(data)?;
    let numbers = lessons
        .iter()
        .flat_map(|q| q.inputs.iter().chain(&q.outputs));
    let bytes = Vec::from_iter(numbers.flat_map(|number| number.to_le_bytes()));
    fs::write(data.join("lessons.bin"), bytes)?;

    // This cost makes a first network whose answers are from 0 to 1.
    let first = training_data::first_network(data, INPUTS, 1, "BINARY_CROSS_ENTROPY", seed)?;
    let setup = Setup::new(options.parse()?, Judge::Data(data.into()));
    let ended = evolve(setup, first, Vec::new(), |_| {})?;
    ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    Ok(Creature::clone(&champion))
}

/// Step 3: how many of `questions` the network answers rightly, and how many there are.
/// An answer above 0.5 is a yes.
fn right(network: &Creature, questions: &[TrainingRecord]) -> Result<[usize; 2], Box<dyn Error>> {
    let mut right = 0;
    for question in questions {
        let yes = network.activate(&question.inputs)?[0] > 0.5;
        right += usize::from(yes == (question.outputs[0] > 0.5));
    }
    Ok([right, questions.len()])
}

/// The same for someone who always says that the next month will be as the last one was.
fn the_same_again(questions: &[TrainingRecord]) -> [usize; 2] {
    let right = questions
        .iter()
        .filter(|question| (question.inputs[INPUTS - 1] > 0.0) == (question.outputs[0] > 0.5));
    [right.count(), questions.len()]
}

/// The same for someone who always says yes.
fn always_yes(questions: &[TrainingRecord]) -> [usize; 2] {
    let yes = questions
        .iter()
        .filter(|question| question.outputs[0] > 0.5);
    [yes.count(), questions.len()]
}

/// How many are right, in percent.
fn share([right, all]: [usize; 2]) -> f64 {
    right as f64 / all as f64 * 100.0
}

/// Step 4: the same on markets of chance with so many `months`: when a month's price is
/// the average of its days, and when it is that of its last day.
fn on_chance(network: &Creature, months: usize) -> Result<[[usize; 2]; 2], Box<dyn Error>> {
    let mut sums = [[0; 2]; 2];
    for seed in 1..=MARKETS {
        let days = by_chance(months, seed);
        for (sum, prices) in sums.iter_mut().zip([averages(&days), ends(&days)]) {
            let Questions { learned, later } = Questions::about(&prices);
            for questions in [learned, later] {
                let [yes, all] = right(network, &questions)?;
                sum[0] += yes;
                sum[1] += all;
            }
        }
    }
    Ok(sums)
}

/// Step 5: how much the answer rises when one month was a good one instead of a bad one,
/// and the others were as usual. The last month comes first.
fn pulls(network: &Creature) -> Result<Vec<f32>, Box<dyn Error>> {
    let mut pulls = Vec::new();
    for month in (0..INPUTS).rev() {
        let answer = |change: f32| {
            let mut months = [0.0; INPUTS];
            months[month] = change;
            network.activate(&months)
        };
        pulls.push(answer(1.0)?[0] - answer(-1.0)?[0]);
    }
    Ok(pulls)
}

/// Step 6: a film of a market of chance. The price moves each day. When a month is over,
/// its average is drawn, and below it whether the month was better than the one before it.
fn film(days: &[f64]) -> String {
    const LEFT: f64 = 110.0;
    const MONTH: f64 = 24.0;
    const HIGH: f64 = 220.0;
    let months = days.len() / DAYS;
    let wide = months as f64 * MONTH;
    let film = Film {
        title: "Stock Market: what averages do",
        about: "The price on a market that only chance moves, day by day, with a line for \
                the average of each month. Below it are two rows of squares, which say \
                whether each month was better or worse than the one before it. For the \
                averages, good months follow good ones and bad months bad ones more often \
                than for the last days of the months.",
        note: "chance alone moves this price",
        width: (LEFT + wide + 150.0) as u32,
        height: (HIGH + 150.0) as u32,
        seconds: 16,
    };
    let most = days.iter().copied().fold(0.0, f64::max);
    let least = days.iter().copied().fold(f64::INFINITY, f64::min);
    let down = |price: f64| (most - price) / (most - least) * HIGH;

    let price = days.iter().enumerate().map(|(day, price)| {
        let across = (day + 1) as f64 / DAYS as f64 * MONTH;
        format!("{across:.1},{:.1}", down(*price))
    });
    // What is right of today can't be seen yet.
    let mut shapes = format!(
        "  <defs>\n  <clipPath id=\"days\"><rect y=\"-5\" width=\"{wide}\" height=\"{}\">{}</rect></clipPath>\n  <clipPath id=\"months\"><rect y=\"-5\" width=\"{wide}\" height=\"{}\">{}</rect></clipPath>\n  </defs>\n  <g transform=\"translate({LEFT},45)\">\n  <polyline points=\"{}\" fill=\"none\" stroke=\"#4a90d9\" stroke-width=\"1.5\" stroke-linejoin=\"round\" clip-path=\"url(#days)\"/>\n  <g clip-path=\"url(#months)\">\n",
        HIGH + 10.0,
        film.glide("width", [0.0, wide]),
        HIGH + 80.0,
        film.jump(
            "width",
            (0..months).map(|month| (month as f64 * MONTH).to_string())
        ),
        Vec::from_iter(price).join(" "),
    );
    let (averages, ends) = (averages(days), ends(days));
    for (month, average) in averages.iter().enumerate() {
        let (left, y) = (month as f64 * MONTH, down(*average));
        shapes += &format!(
            "  <line x1=\"{left}\" y1=\"{y:.1}\" x2=\"{}\" y2=\"{y:.1}\" stroke=\"#c0392b\" stroke-width=\"3\"/>\n",
            left + MONTH
        );
    }
    let rows = [("averages", &averages), ("last days", &ends)];
    for (row, (_, prices)) in rows.iter().enumerate() {
        let top = HIGH + 20.0 + row as f64 * 26.0;
        for (month, pair) in prices.windows(2).enumerate() {
            let colour = if pair[1] > pair[0] {
                "#2e7d32"
            } else {
                "#ef9a3c"
            };
            shapes += &format!(
                "  <rect x=\"{}\" y=\"{top}\" width=\"{}\" height=\"18\" fill=\"{colour}\"/>\n",
                (month + 1) as f64 * MONTH + 1.0,
                MONTH - 2.0
            );
        }
    }
    shapes += "  </g>\n";
    for (row, (name, prices)) in rows.iter().enumerate() {
        let y = HIGH + 33.0 + row as f64 * 26.0;
        let same = prices
            .windows(3)
            .filter(|three| (three[1] > three[0]) == (three[2] > three[1]));
        shapes += &format!(
            "  <text x=\"-12\" y=\"{y}\" text-anchor=\"end\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#444\">{name}</text>\n  <text x=\"{}\" y=\"{y}\" font-family=\"sans-serif\" font-size=\"11\" fill=\"#666\">{} of {} are the same again</text>\n",
            wide + 8.0,
            same.count(),
            months - 2
        );
    }
    film.svg(&(shapes + "  </g>\n"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use neat_ai_examples::by_hand;

    /// A network that says "the same again".
    fn same_again() -> Creature {
        let neurons = [("output-0", "LOGISTIC", 0.0)];
        by_hand::network(INPUTS, &neurons, &[("input-9", "output-0", 1.0)]).expect("a network")
    }

    /// Which runs find something depends on the processor, in the last digits of some
    /// numbers. So this takes the first of ten runs that look good on the later months.
    #[test]
    fn what_it_learns_from_averages_holds_for_chance_too() {
        let prices = real().expect("prices");
        let Questions { learned, later } = Questions::about(&prices);
        let folder = std::env::temp_dir().join(format!("stock-market-{}", std::process::id()));
        let mut runs = (1..11).map(|seed| learn(seed, OPTIONS, &learned, &folder).expect("one"));
        let champion = runs.find(|network| share(right(network, &later).expect("answers")) > 55.0);
        fs::remove_dir_all(folder).expect("the folder goes");

        let champion = champion.expect("a run that looks good");
        let on_chance = on_chance(&champion, prices.len()).expect("answers");
        let [of_averages, of_ends] = on_chance.map(share);
        assert!(of_averages > 53.0, "{of_averages}");
        assert!((of_ends - 50.0).abs() < 1.5, "{of_ends}");
        // It goes by the last month more than by any other.
        let pulls = pulls(&champion).expect("answers");
        assert!(
            pulls[1..].iter().all(|pull| pull.abs() < pulls[0]),
            "{pulls:?}"
        );
    }

    #[test]
    fn rules_and_networks_are_judged_alike() {
        let question = |last: f32, answer: f32| TrainingRecord {
            inputs: [vec![0.0; INPUTS - 1], vec![last]].concat(),
            outputs: vec![answer],
        };
        let questions = [
            question(1.0, 1.0),
            question(2.0, 1.0),
            question(-1.0, 0.0),
            question(-1.0, 1.0),
        ];
        assert_eq!(the_same_again(&questions), [3, 4]);
        assert_eq!(always_yes(&questions[1..]), [2, 3]);
        assert_eq!(right(&same_again(), &questions).expect("answers"), [3, 4]);
        assert_eq!(share([3, 4]), 75.0);
    }

    #[test]
    fn a_pull_is_from_a_bad_month_to_a_good_one() {
        let pulls = pulls(&same_again()).expect("answers");
        let logistic = |x: f32| 1.0 / (1.0 + (-x).exp());
        assert!((pulls[0] - (logistic(1.0) - logistic(-1.0))).abs() < 1e-6);
        assert_eq!(pulls[1..], [0.0; INPUTS - 1]);
    }

    #[test]
    fn the_film_shows_each_month() {
        let svg = film(&by_chance(24, FILM));
        // The averages, and two squares for each month but the first.
        assert_eq!(svg.matches("<line").count(), 24);
        assert_eq!(svg.matches("height=\"18\"").count(), 2 * 23);
        assert!(svg.contains(">averages<") && svg.contains(">last days<"));
        for count in [13, 11] {
            assert!(svg.contains(&format!(">{count} of 22 are the same again<")));
        }
        assert!(svg.len() < 50_000, "{}", svg.len());
    }
}
