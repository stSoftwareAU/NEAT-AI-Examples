//! # Cart-Pole: learning by playing
//!
//! The examples before this one learn from a table of questions with their answers.
//! Here nobody knows the answers. A pole stands on a cart, and a network pushes the cart
//! to the left or to the right, fifty times a second, so that the pole stays up. All it
//! ever hears is how long that went well.
//!
//! 1. **The game** is in `cart.rs`. NEAT-AI plays anything that is an `Environment`.
//! 2. **Evolve.** In every generation each network plays thirty new episodes. The best
//!    of them have children.
//! 3. **Check** the champion with a thousand episodes that it has not played before.
//! 4. **Draw** how the networks got better, and a film of the champion.
//!
//! Run it with `cargo run --release --example cart_pole`.

mod cart;

use std::error::Error;
use std::fs;
use std::path::Path;

use cart::{Balance, Cart, MOST_STEPS};
use neat_ai::episodes::{Player, play};
use neat_ai::evolve::events::{Happening, Milestone, Note};
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::Creature;
use neat_ai::random::Numbers;
use neat_ai_examples::film::{Film, moments};
use neat_ai_examples::line_chart::{Line, LineChart};

/// How to evolve. `getting_started` and `intelligent_design` explain the other options.
///
/// - `episodesPerCreature`: how many episodes each network plays in a generation.
/// - `targetError`: the error is the share of the steps that were lost. With 0.04 the
///   pole stays up for 480 of the 500 steps.
/// - `statistics`: tell how it goes after 1, 2, 5, 10, 20, 50, … generations.
const OPTIONS: &str = r#"{
    "seed": 2,
    "populationSize": 60,
    "mutationRate": 0.5,
    "episodesPerCreature": 30,
    "targetError": 0.04,
    "timeoutMinutes": 5,
    "statistics": true
}"#;

/// The seeds of the episodes that check the champion start here.
const CHECKS: u32 = 1_000_000;

/// What the evolution came to.
struct Learned {
    champion: Creature,
    milestones: Vec<Milestone>,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("🎢 Cart-Pole: learning by playing\n");
    let learned = learn(OPTIONS)?;

    println!("Generation   Steps of {MOST_STEPS}   Neurons   Synapses");
    for milestone in &learned.milestones {
        println!(
            "{:>10}   {:>12.0}   {:>7}   {:>8}",
            milestone.generation,
            steps(milestone),
            milestone.best_neurons,
            milestone.best_synapses
        );
    }

    let played = check(&learned.champion, 1000)?;
    let mean = f64::from(played.iter().sum::<u32>()) / played.len() as f64;
    let full = played.iter().filter(|&&steps| steps == MOST_STEPS).count();
    println!("\nIn 1000 episodes that it had not played before:");
    println!("  the champion kept the pole up for {mean:.0} steps on average,");
    println!("  and in {full} of them to the end.");

    let folder = Path::new(".cart-pole");
    fs::create_dir_all(folder)?;
    fs::write(folder.join("champion.json"), learned.champion.to_json()?)?;
    fs::write(folder.join("progress.svg"), chart(&learned.milestones)?)?;
    let mut game = Balance::new();
    play(&mut game, &learned.champion, CHECKS)?;
    fs::write(folder.join("film.svg"), film(&game.seen))?;
    println!(
        "\nThe champion, a chart and a film of it are in {}.",
        folder.display()
    );
    Ok(())
}

/// Step 2.
fn learn(options: &str) -> Result<Learned, Box<dyn Error>> {
    // Four inputs, one output, no hidden neurons, and random weights.
    let numbers = Numbers::new(Some(2));
    let first = Creature::new(4, 1, &mut || numbers.next())?;

    // NEAT-AI makes a game of its own for each thread.
    let judge = Judge::Episodes(Player::of(Balance::new));
    let setup = Setup::new(options.parse()?, judge);
    let mut milestones = Vec::new();
    let ended = evolve(setup, first, Vec::new(), |note| {
        if let Note::Event(event) = note
            && let Happening::EvolverlMilestone(milestone) = event.what
        {
            milestones.push(milestone);
        }
    })?;
    ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    Ok(Learned {
        champion: Creature::clone(&champion),
        milestones,
    })
}

/// How long the best network kept the pole up, on average. Its score is the mean reward,
/// which is the share of the steps that were lost, below 0.
fn steps(milestone: &Milestone) -> f64 {
    (1.0 + milestone.best_score) * f64::from(MOST_STEPS)
}

/// Step 3: how many steps `network` keeps the pole up in each of `count` new episodes.
fn check(network: &Creature, count: u32) -> Result<Vec<u32>, Box<dyn Error>> {
    let mut game = Balance::new();
    let mut steps = |seed| -> Result<u32, Box<dyn Error>> {
        Ok(play(&mut game, network, CHECKS + seed)?.trial.steps)
    };
    (0..count).map(&mut steps).collect()
}

/// How the best network of the generation got better.
fn chart(milestones: &[Milestone]) -> Result<String, Box<dyn Error>> {
    // A log scale has no place for 0. Half a step in thirty episodes is as good.
    let lost = |milestone: &Milestone| (-milestone.best_score).max(0.5 / 30.0 / 500.0);
    let points = milestones
        .iter()
        .map(|at| (at.generation as usize, lost(at)));
    let points: Vec<_> = points.collect();
    let chart = LineChart {
        title: "Cart-Pole: how the networks learned to balance",
        across: "generation",
        up: "share of the steps that the best network lost",
        lines: &[Line {
            name: "best network",
            colour: "#1f77b4",
            points: &points,
        }],
    };
    chart.svg()
}

/// A film of an episode.
fn film(seen: &[Cart]) -> String {
    const GROUND: f64 = 260.0;
    const TOP: f64 = GROUND - 28.0;
    /// The track is 4.8 m long, and the pole 1 m.
    const METRE: f64 = 75.0;
    const POLE: f64 = 140.0;

    let seen_all = seen.len() - 1;
    let film = Film {
        title: "Cart-Pole: the champion at work",
        about: "A cart moves left and right under a pole, so that the pole stays up.",
        note: &format!("{seen_all} steps"),
        width: 480,
        height: 320,
        seconds: 6,
    };
    let seen = moments(seen, 60);
    let middle = |cart: &Cart| 240.0 + cart.place * METRE;
    let places = || seen.iter().map(middle);
    let (left, hub) = (
        film.glide("x", places().map(|place| place - 30.0)),
        film.glide("cx", places()),
    );
    let foot = film.glide("x1", places());
    let tip = |cart: &Cart| middle(cart) + cart.lean.sin() * POLE;
    let tips = film.glide("x2", seen.iter().map(tip));
    let heights = film.glide("y2", seen.iter().map(|cart| TOP - cart.lean.cos() * POLE));
    // What does not play films shows the cart in the middle.
    let shapes = format!(
        r##"  <line x1="30" y1="{GROUND}" x2="450" y2="{GROUND}" stroke="#888" stroke-width="2"/>
  <rect x="210" y="{TOP}" width="60" height="28" fill="#4a90d9" stroke="#1f4d80">{left}</rect>
  <line x1="240" y1="{TOP}" x2="240" y2="{}" stroke="#e74c3c" stroke-width="8" stroke-linecap="round">{foot}{tips}{heights}</line>
  <circle cx="240" cy="{TOP}" r="5" fill="#1f4d80">{hub}</circle>
"##,
        TOP - POLE
    );
    film.svg(&shapes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use neat_ai_examples::seeds::seeds;

    #[test]
    fn networks_learn_to_balance() {
        // A hundred generations are plenty: one that gets stuck gives way to the next seed.
        let options = OPTIONS.replace("\"statistics\"", "\"iterations\": 100, \"statistics\"");
        let mut runs = seeds(&options).map(|options| learn(&options).expect("a champion"));
        let balances = |run: &Learned| run.milestones.last().is_some_and(|it| steps(it) >= 480.0);
        let Learned {
            champion,
            milestones,
        } = runs.find(balances).expect("a run that learns it");
        // The best of the first networks is far worse.
        let [first, .., last] = &milestones[..] else {
            panic!("{milestones:?}");
        };
        assert!(steps(first) + 100.0 < steps(last), "{milestones:?}");
        // What the champion learned holds for new episodes too.
        let played = check(&champion, 200).expect("it plays");
        let mean = played.iter().sum::<u32>() / 200;
        assert!(mean >= 400, "{mean}");

        let chart = chart(&milestones).expect("a chart");
        assert!(chart.contains("best network"));
    }

    #[test]
    fn a_film_shows_the_whole_episode() {
        let lean = |lean| Cart {
            lean,
            ..Cart::default()
        };
        let svg = film(&[lean(0.0), lean(0.1), lean(0.2)]);
        assert!(svg.contains(">2 steps<"), "{svg}");
        assert!(svg.contains(r#""x" values="210;210;210""#), "{svg}");
        assert!(svg.contains(r#""x2" values="240;253.98;267.81""#), "{svg}");
    }
}
