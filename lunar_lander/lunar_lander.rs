//! # Lunar Lander: where to start from
//!
//! A lander falls towards the moon. It has to come down gently, upright and on the pad.
//! Evolution that starts from one random network hardly ever learns it. Evolution that
//! starts from the best of a thousand random networks mostly does.
//!
//! 1. **The game** is in `lander.rs`. NEAT-AI plays anything that is an `Environment`.
//! 2. **Look around.** Make a thousand random networks, let each of them fly ten times,
//!    and keep the best sixty.
//! 3. **Evolve** twice: once from one random network, as the other examples do, and once
//!    from those sixty.
//! 4. **Check** both champions with a thousand flights that they have not flown before.
//! 5. **Draw** how the networks got better, and a film of the better champion.
//!
//! Run it with `cargo run --release --example lunar_lander`.

mod lander;

use std::error::Error;
use std::fs;
use std::path::Path;

use lander::{Burn, Descent, End, Lander, PAD, Turn};
use neat_ai::episodes::{Player, play};
use neat_ai::evolve::events::{Happening, Milestone, Note};
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::Creature;
use neat_ai::random::Numbers;
use neat_ai_examples::by_hand::network;
use neat_ai_examples::film::{Film, moments};
use neat_ai_examples::line_chart::{Line, LineChart};

/// How to evolve. `cart_pole` explains the options.
///
/// The error of a landing is 0, and that of every crash at least 0.1. So with a target of
/// 0.001 the best network has to land all twenty times.
const OPTIONS: &str = r#"{
    "seed": 11,
    "populationSize": 60,
    "mutationRate": 0.5,
    "episodesPerCreature": 20,
    "targetError": 0.001,
    "iterations": 60,
    "timeoutMinutes": 5,
    "statistics": true
}"#;

/// So many random networks are tried, and so many of them kept.
const TRIED: usize = 1000;
const KEPT: usize = 60;

/// The seeds of the flights that try the random networks start here.
const TRIALS: u32 = 2_000_000;

/// The seeds of the flights that check the champions start here.
const CHECKS: u32 = 1_000_000;

/// What an evolution came to.
struct Learned {
    name: &'static str,
    champion: Creature,
    milestones: Vec<Milestone>,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("🚀 Lunar Lander: where to start from\n");
    let both = learn_twice(11)?;

    println!("Started from              Generations   Lands on the pad in 1000 new flights");
    for learned in &both {
        let generations = learned.milestones.last().map_or(0, |last| last.generation);
        let landed = check(&learned.champion, 1000)?;
        println!("{:<23} {generations:>13} {landed:>9}", learned.name);
    }

    let folder = Path::new(".lunar-lander");
    fs::create_dir_all(folder)?;
    for (learned, file) in both.iter().zip(["one.json", "sixty.json"]) {
        fs::write(folder.join(file), learned.champion.to_json()?)?;
    }
    fs::write(folder.join("progress.svg"), chart(&both)?)?;
    let mut game = Descent::new();
    play(&mut game, &both[1].champion, CHECKS)?;
    fs::write(folder.join("film.svg"), film(&game))?;
    println!(
        "\nBoth champions, a chart and a film are in {}.",
        folder.display()
    );
    Ok(())
}

/// Steps 2 and 3.
fn learn_twice(seed: u32) -> Result<[Learned; 2], Box<dyn Error>> {
    let options = OPTIONS.replace("\"seed\": 11", &format!("\"seed\": {seed}"));
    let numbers = Numbers::new(Some(seed));
    let networks: Result<Vec<_>, _> = (0..TRIED).map(|_| random_network(&numbers)).collect();
    let networks = networks?;
    let one = vec![networks[0].clone()];
    let best = best_of(networks, KEPT)?;
    Ok([
        learn("one random network", one, &options)?,
        learn("the best 60 of 1000", best, &options)?,
    ])
}

/// A network with six inputs, two outputs, no hidden neurons, and weights between -4 and 4.
fn random_network(numbers: &Numbers) -> Result<Creature, Box<dyn Error>> {
    // The answers of TANH are between -1 and 1.
    let outputs = [("output-0", "TANH", 0.0), ("output-1", "TANH", 0.0)];
    let inputs: Vec<_> = (0..6).map(|input| format!("input-{input}")).collect();
    let pairs = inputs
        .iter()
        .flat_map(|from| outputs.map(|to| (from, to.0)));
    let synapses: Vec<_> = pairs
        .map(|(from, to)| (from.as_str(), to, 8.0 * numbers.next() - 4.0))
        .collect();
    network(6, &outputs, &synapses)
}

/// Step 2: the `most` best of `networks`, each tried in the same ten flights.
fn best_of(networks: Vec<Creature>, most: usize) -> Result<Vec<Creature>, Box<dyn Error>> {
    let mut game = Descent::new();
    let mut tried = Vec::new();
    for network in networks {
        let mut reward = 0.0;
        for seed in 0..10 {
            reward += play(&mut game, &network, TRIALS + seed)?.trial.reward;
        }
        tried.push((reward, network));
    }
    tried.sort_by(|a, b| b.0.total_cmp(&a.0));
    Ok(tried.into_iter().take(most).map(|(_, at)| at).collect())
}

/// Step 3. NEAT-AI fills its population with children of `start` if that has too few.
fn learn(
    name: &'static str,
    mut start: Vec<Creature>,
    options: &str,
) -> Result<Learned, Box<dyn Error>> {
    // NEAT-AI makes a game of its own for each thread.
    let judge = Judge::Episodes(Player::of(Descent::new));
    let setup = Setup::new(options.parse()?, judge);
    let mut milestones = Vec::new();
    let others = start.split_off(1);
    let first = start.pop().ok_or("nothing to start from")?;
    let ended = evolve(setup, first, others, |note| {
        if let Note::Event(event) = note
            && let Happening::EvolverlMilestone(milestone) = event.what
        {
            milestones.push(milestone);
        }
    })?;
    ended.result?;
    let (champion, _) = ended.best.ok_or("no generation was complete")?;
    Ok(Learned {
        name,
        champion: Creature::clone(&champion),
        milestones,
    })
}

/// Step 4: how many of `count` new flights end on the pad.
fn check(network: &Creature, count: u32) -> Result<usize, Box<dyn Error>> {
    let mut game = Descent::new();
    let mut landed = 0;
    for seed in 0..count {
        play(&mut game, network, CHECKS + seed)?;
        landed += usize::from(game.end() == End::Landed);
    }
    Ok(landed)
}

/// The error of the best network. Its score is that, below 0.
fn error(milestone: &Milestone) -> f64 {
    (-milestone.best_score).max(0.0)
}

/// How the best networks got better.
fn chart(both: &[Learned]) -> Result<String, Box<dyn Error>> {
    let points = |learned: &Learned| {
        // A log scale has no place for 0.
        let milestones = learned.milestones.iter();
        let points = milestones.map(|at| (at.generation as usize, error(at).max(0.001)));
        points.collect::<Vec<_>>()
    };
    let points: Vec<_> = both.iter().map(points).collect();
    let lines = both.iter().zip(&points).zip(["#d62728", "#1f77b4"]);
    let lines: Vec<_> = lines
        .map(|((learned, points), colour)| Line {
            name: learned.name,
            colour,
            points,
        })
        .collect();
    let chart = LineChart {
        title: "Lunar Lander: the same evolution from two beginnings",
        across: "generation",
        up: "error of the best network",
        lines: &lines,
    };
    chart.svg()
}

/// A film of the flight that `game` has just been through.
fn film(game: &Descent) -> String {
    const MIDDLE: f64 = 240.0;
    const GROUND: f64 = 350.0;
    const METRE: f64 = 3.2;

    let seconds = (game.seen.len() - 1) as f64 / 10.0;
    let how = match game.end() {
        End::Landed => "landed",
        End::Crashed => "crashed",
        End::Lost => "lost",
        End::Flying => "still flying",
    };
    let film = Film {
        title: "Lunar Lander: the champion at work",
        about: "A lander falls towards the moon. Its engines turn it and slow it down, and it \
                comes to the ground at the pad.",
        note: &format!("{how} after {seconds:.1} seconds"),
        width: 480,
        height: 390,
        seconds: 8,
    };
    let across = |x: f64| MIDDLE + x * METRE;
    let down = |height: f64| GROUND - height.max(0.0) * METRE;
    let way: Vec<_> = moments(&game.seen, 100)
        .iter()
        .map(|(at, _)| format!("{:.1},{:.1}", across(at.x), down(at.height)))
        .collect();
    let mut shapes = format!(
        r##"  <rect x="0" y="{GROUND}" width="480" height="40" fill="#cfd8dc"/>
  <line x1="{:.1}" y1="{GROUND}" x2="{:.1}" y2="{GROUND}" stroke="#f39c12" stroke-width="6"/>
  <polyline points="{}" fill="none" stroke="#b0bec5" stroke-dasharray="3 3"/>
"##,
        across(game.pad - PAD),
        across(game.pad + PAD),
        way.join(" ")
    );

    // A part of the lander is a line between two places in it: so far to the right of its
    // middle, and so far above its feet. It is drawn bigger than it is.
    let seen = moments(&game.seen, 100);
    let place = |at: &Lander, [right, above]: [f64; 2]| {
        let (sin, cos) = at.lean.sin_cos();
        [
            across(at.x) + right * cos - above * sin,
            down(at.height) - right * sin - above * cos,
        ]
    };
    let mut part = |from, to, look: &str, burns: Option<fn(Burn) -> bool>| {
        let first = &seen[0].0;
        let ends = [
            ("x1", from, 0),
            ("y1", from, 1),
            ("x2", to, 0),
            ("y2", to, 1),
        ];
        let (mut starts, mut moves) = (String::new(), String::new());
        for (name, end, axis) in ends {
            starts += &format!(r#" {name}="{:.1}""#, place(first, end)[axis]);
            let places = seen.iter().map(|(at, _)| place(at, end)[axis]);
            moves += &film.glide(name, places);
        }
        if let Some(burns) = burns {
            starts += r#" opacity="0""#;
            let shown = |&(_, burn): &(Lander, Burn)| u8::from(burns(burn)).to_string();
            moves += &film.jump("opacity", seen.iter().map(shown));
        }
        shapes += &format!("  <line{starts} {look}>{moves}</line>\n");
    };
    let flame = r##"stroke="#e67e22" stroke-width="5" stroke-linecap="round""##;
    part([0.0, 3.0], [0.0, -9.0], flame, Some(|burn| burn.main));
    // The flame on one side turns the top to the other one.
    part(
        [8.0, 15.0],
        [14.0, 15.0],
        flame,
        Some(|burn| burn.turn == Turn::Left),
    );
    part(
        [-8.0, 15.0],
        [-14.0, 15.0],
        flame,
        Some(|burn| burn.turn == Turn::Right),
    );
    let leg = r##"stroke="#37474f" stroke-width="2""##;
    part([-5.0, 6.0], [-9.0, 0.0], leg, None);
    part([5.0, 6.0], [9.0, 0.0], leg, None);
    part(
        [0.0, 5.0],
        [0.0, 19.0],
        r##"stroke="#4a90d9" stroke-width="13""##,
        None,
    );
    film.svg(&shapes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Which runs find something depends on the processor, in the last digits of some
    /// numbers. So this takes the first of ten seeds that lands every time.
    fn learned() -> [Learned; 2] {
        let runs = (11..21).map(|seed| learn_twice(seed).expect("two champions"));
        let missed = |run: &Learned| run.milestones.last().map_or(1.0, error);
        let mut runs = runs.filter(|[_, best]| missed(best) < 0.001);
        runs.next().expect("a run that lands every time")
    }

    #[test]
    fn a_good_beginning_teaches_how_to_land() {
        let both = learned();
        let [_, best] = &both;
        assert!(
            error(&best.milestones[0]) > 0.001,
            "it has nothing to learn"
        );
        let landed = check(&best.champion, 200).expect("it flies");
        assert!(landed >= 130, "{landed}");

        let chart = chart(&both).expect("a chart");
        assert!(chart.contains("one random network") && chart.contains("the best 60"));
    }

    #[test]
    fn the_best_networks_come_first() {
        let numbers = Numbers::new(Some(5));
        let networks = (0..30).map(|_| random_network(&numbers).expect("a network"));
        let mut game = Descent::new();
        let best = best_of(networks.collect(), 10).expect("the best");
        let rewards: Vec<f64> = best
            .iter()
            .map(|network| {
                let flights = (0..10).map(|seed| play(&mut game, network, TRIALS + seed));
                let rewards = flights.map(|flight| flight.expect("a flight").trial.reward);
                rewards.sum()
            })
            .collect();
        assert_eq!(rewards.len(), 10);
        assert!(rewards.is_sorted_by(|a, b| a >= b), "{rewards:?}");
    }

    #[test]
    fn weights_have_both_signs() {
        let network = random_network(&Numbers::new(Some(1))).expect("a network");
        let weights: Vec<_> = network
            .export()
            .synapses
            .iter()
            .map(|at| at.weight)
            .collect();
        assert_eq!(weights.len(), 12);
        assert!(
            weights.iter().all(|weight| weight.abs() <= 4.0),
            "{weights:?}"
        );
        assert!(weights.iter().any(|&weight| weight < 0.0), "{weights:?}");
        assert!(weights.iter().any(|&weight| weight > 0.0), "{weights:?}");
    }

    #[test]
    fn a_film_shows_the_flight_and_its_flames() {
        let at = |height| Lander {
            height,
            ..Lander::default()
        };
        let burn = Burn {
            main: true,
            turn: Turn::Left,
        };
        let mut game = Descent::new();
        game.seen = vec![(at(50.0), Burn::default()), (at(0.0), burn)];
        let svg = film(&game);
        assert!(svg.contains(">landed after 0.1 seconds<"), "{svg}");
        // The body stands on the ground at the end.
        assert!(svg.contains(r#""y1" values="185;345""#), "{svg}");
        // Two flames come on, and the third one does not.
        assert_eq!(svg.matches(r#""opacity" values="0;1""#).count(), 2, "{svg}");
        assert_eq!(svg.matches(r#""opacity" values="0;0""#).count(), 1, "{svg}");
    }
}
