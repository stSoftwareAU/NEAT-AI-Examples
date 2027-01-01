//! # Mountain Car: when the way there leads away first
//!
//! A car stands in a valley, and a flag on the hill to its right. The engine is too weak
//! to drive up there. The car has to roll back up the other hill first, again and again,
//! until it has swung high enough. Nobody tells the networks. They only hear how high
//! they got.
//!
//! 1. **The game** is in `car.rs`. NEAT-AI plays anything that is an `Environment`.
//! 2. **Evolve.** In every generation each network plays thirty new episodes. The best
//!    of them have children.
//! 3. **Check** the champion with a thousand episodes that it has not played before.
//! 4. **Draw** how the networks got better, and a film of the champion.
//!
//! Run it with `cargo run --release --example mountain_car`.

mod car;

use std::error::Error;
use std::fs;
use std::path::Path;

use car::{Car, Climb, FLAG, MOST_STEPS, ROAD, height};
use neat_ai::episodes::{Player, play};
use neat_ai::evolve::events::{Happening, Milestone, Note};
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::Creature;
use neat_ai::random::Numbers;
use neat_ai_examples::film::{Film, moments};
use neat_ai_examples::line_chart::{Line, LineChart};

/// How to evolve. `cart_pole` explains the options.
///
/// The error is how much of the climb was missing, and 0 at the flag. With a target of
/// 0.001 the best network has to reach the flag in all thirty episodes.
const OPTIONS: &str = r#"{
    "seed": 4,
    "populationSize": 60,
    "mutationRate": 0.5,
    "episodesPerCreature": 30,
    "targetError": 0.001,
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
    println!("🚗 Mountain Car: when the way there leads away first\n");
    let learned = learn(OPTIONS)?;

    println!("Generation   Climb missing   Neurons   Synapses");
    for milestone in &learned.milestones {
        println!(
            "{:>10}   {:>13.3}   {:>7}   {:>8}",
            milestone.generation,
            missing(milestone),
            milestone.best_neurons,
            milestone.best_synapses
        );
    }

    let arrived = check(&learned.champion, 1000)?;
    println!("\nIn 1000 episodes that it had not played before:");
    println!("  the champion reached the flag in {},", arrived.len());
    if let Some(steps) = mean(&arrived) {
        println!("  after {steps:.0} of the {MOST_STEPS} steps on average.");
    }

    let folder = Path::new(".mountain-car");
    fs::create_dir_all(folder)?;
    fs::write(folder.join("champion.json"), learned.champion.to_json()?)?;
    fs::write(folder.join("progress.svg"), chart(&learned.milestones)?)?;
    let mut game = Climb::new();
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
    // Two inputs, three outputs, no hidden neurons, and random weights.
    let numbers = Numbers::new(Some(4));
    let first = Creature::new(2, 3, &mut || numbers.next())?;

    // NEAT-AI makes a game of its own for each thread.
    let judge = Judge::Episodes(Player::of(Climb::new));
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

/// How much of the climb the best network missed, on average. Its score is that, below 0.
fn missing(milestone: &Milestone) -> f64 {
    (-milestone.best_score).max(0.0)
}

/// Step 3: after how many steps `network` reaches the flag, for those of `count` new
/// episodes in which it does.
fn check(network: &Creature, count: u32) -> Result<Vec<u32>, Box<dyn Error>> {
    let mut game = Climb::new();
    let mut arrived = Vec::new();
    for seed in 0..count {
        let trial = play(&mut game, network, CHECKS + seed)?.trial;
        if game.seen.last().is_some_and(|car| car.place >= FLAG) {
            arrived.push(trial.steps);
        }
    }
    Ok(arrived)
}

fn mean(steps: &[u32]) -> Option<f64> {
    let sum = f64::from(steps.iter().sum::<u32>());
    (!steps.is_empty()).then(|| sum / steps.len() as f64)
}

/// How the best network of the generation got better.
fn chart(milestones: &[Milestone]) -> Result<String, Box<dyn Error>> {
    // A log scale has no place for 0.
    let points = milestones
        .iter()
        .map(|at| (at.generation as usize, missing(at).max(0.001)));
    let points: Vec<_> = points.collect();
    let chart = LineChart {
        title: "Mountain Car: how the networks learned to swing",
        across: "generation",
        up: "how much of the climb the best network missed",
        lines: &[Line {
            name: "best network",
            colour: "#1f77b4",
            points: &points,
        }],
    };
    chart.svg()
}

/// A film of an episode.
fn film(seen: &[Car]) -> String {
    /// The car is this big.
    const RADIUS: f64 = 8.0;

    let across = |place: f64| 30.0 + (place - ROAD[0]) / (ROAD[1] - ROAD[0]) * 420.0;
    let down = |place: f64| 290.0 - height(place) * 220.0;

    let road = (0..=60).map(|part| ROAD[0] + (ROAD[1] - ROAD[0]) * f64::from(part) / 60.0);
    let road: Vec<_> = road
        .map(|place| format!("{:.1},{:.1}", across(place), down(place)))
        .collect();
    let (flag, foot) = (across(FLAG), down(FLAG));

    let steps = seen.len() - 1;
    let film = Film {
        title: "Mountain Car: the champion at work",
        about: "A car rolls back and forth in a valley, higher each time, until it reaches \
                the flag on the hill to the right.",
        note: &format!("{steps} steps"),
        width: 480,
        height: 320,
        seconds: 6,
    };
    // The car is quick at the bottom, and so needs more moments than other films.
    let seen = moments(seen, 100);
    let lefts = film.glide("cx", seen.iter().map(|car| across(car.place)));
    let tops = film.glide("cy", seen.iter().map(|car| down(car.place) - RADIUS));
    let (left, top) = (across(seen[0].place), down(seen[0].place) - RADIUS);
    let shapes = format!(
        r##"  <polygon points="30,290 {} 450,290" fill="#a5d6a7" stroke="#33691e"/>
  <line x1="{flag:.1}" y1="{foot:.1}" x2="{flag:.1}" y2="{:.1}" stroke="#222" stroke-width="2"/>
  <polygon points="{flag:.1},{:.1} {:.1},{:.1} {flag:.1},{:.1}" fill="#f1c40f" stroke="#b7950b"/>
  <circle cx="{left:.1}" cy="{top:.1}" r="{RADIUS}" fill="#e74c3c" stroke="#222">{lefts}{tops}</circle>
"##,
        road.join(" "),
        foot - 36.0,
        foot - 36.0,
        flag - 18.0,
        foot - 28.0,
        foot - 20.0,
    );
    film.svg(&shapes)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn networks_learn_to_swing() {
        let Learned {
            champion,
            milestones,
        } = learn(OPTIONS).expect("a champion");
        // At random they do not get far.
        assert!(missing(&milestones[0]) > 0.3, "{milestones:?}");
        // What the champion learned holds for new episodes too.
        let arrived = check(&champion, 200).expect("it plays");
        assert!(arrived.len() >= 160, "{}", arrived.len());

        let last = milestones.last().expect("a milestone");
        assert!(missing(last) <= 0.001, "{milestones:?}");
        let chart = chart(&milestones).expect("a chart");
        assert!(chart.contains("best network"));
    }

    #[test]
    fn a_film_shows_the_whole_episode() {
        let at = |place| Car { place, speed: 0.0 };
        let svg = film(&[at(-0.5), at(-1.2), at(0.6)]);
        assert!(svg.contains(">2 steps<"), "{svg}");
        assert!(svg.contains(r#""cx" values="193.33;30;450""#), "{svg}");
        assert!(svg.contains(r#""cy" values="259.75;"#), "{svg}");
    }

    #[test]
    fn the_mean_of_nothing_is_none() {
        assert_eq!(mean(&[1, 2]), Some(1.5));
        assert_eq!(mean(&[]), None);
    }
}
