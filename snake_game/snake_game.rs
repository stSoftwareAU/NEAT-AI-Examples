//! # Snake: whose eyes does a network look through?
//!
//! A snake has to find food, without running into a wall or into itself. What a network
//! sees of the board decides how fast it learns that. Here it looks from the snake's own
//! head: what is ahead, to the left and to the right. So what it learns about one wall
//! holds for all four.
//!
//! 1. **The game** is in `snake.rs`. NEAT-AI plays anything that is an `Environment`.
//! 2. **Evolve.** In every generation each network plays ten new episodes. The best of
//!    them have children.
//! 3. **Check** the champion with a thousand episodes that it has not played before, and
//!    that go on until the snake dies.
//! 4. **Draw** how the networks got better, and a film of the champion.
//!
//! Run it with `cargo run --release --example snake_game`.

mod snake;

use std::error::Error;
use std::fs;
use std::path::Path;

use neat_ai::episodes::{Player, play};
use neat_ai::evolve::events::{Happening, Milestone, Note};
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::Creature;
use neat_ai::random::Numbers;
use neat_ai_examples::film::Film;
use neat_ai_examples::line_chart::{Line, LineChart};
use snake::{Board, ENOUGH, SIDE, Snake};

/// How to evolve. `cart_pole` explains the options.
///
/// The error is the share of the twenty pieces of food that were missing. With a target of
/// 0.05 the best network has to find 19 on average.
const OPTIONS: &str = r#"{
    "seed": 9,
    "populationSize": 60,
    "mutationRate": 0.5,
    "episodesPerCreature": 10,
    "targetError": 0.05,
    "timeoutMinutes": 5,
    "statistics": true
}"#;

/// The seeds of the episodes that check the champion start here.
const CHECKS: u32 = 1_000_000;

/// A snake that fills the board has eaten this much. So no episode is won before.
const ALL: u32 = (SIDE * SIDE) as u32 - 3;

/// What the evolution came to.
struct Learned {
    champion: Creature,
    milestones: Vec<Milestone>,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("🐍 Snake: whose eyes does a network look through?\n");
    let learned = learn(OPTIONS)?;

    println!("Generation   Food found   Neurons   Synapses");
    for milestone in &learned.milestones {
        println!(
            "{:>10}   {:>10.1}   {:>7}   {:>8}",
            milestone.generation,
            f64::from(ENOUGH) * (1.0 - missing(milestone)),
            milestone.best_neurons,
            milestone.best_synapses
        );
    }

    let mut eaten = check(&learned.champion, 1000)?;
    eaten.sort_unstable();
    let mean = f64::from(eaten.iter().sum::<u32>()) / eaten.len() as f64;
    println!("\nIn 1000 episodes that it had not played before, until the snake died:");
    println!("  the champion found {mean:.1} pieces of food on average,");
    println!(
        "  {} in the worst episode and {} in the best.",
        eaten[0],
        eaten[eaten.len() - 1]
    );

    let folder = Path::new(".snake-game");
    fs::create_dir_all(folder)?;
    fs::write(folder.join("champion.json"), learned.champion.to_json()?)?;
    fs::write(folder.join("progress.svg"), chart(&learned.milestones)?)?;
    let mut game = Snake::new(ENOUGH);
    play(&mut game, &learned.champion, CHECKS)?;
    fs::write(folder.join("film.svg"), film(&game.film))?;
    println!(
        "\nThe champion, a chart and a film of it are in {}.",
        folder.display()
    );
    Ok(())
}

/// Step 2.
fn learn(options: &str) -> Result<Learned, Box<dyn Error>> {
    // Five inputs, three outputs, no hidden neurons, and random weights.
    let numbers = Numbers::new(Some(9));
    let first = Creature::new(5, 3, &mut || numbers.next())?;

    // NEAT-AI makes a game of its own for each thread.
    let judge = Judge::Episodes(Player::of(|| Snake::new(ENOUGH)));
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

/// The share of the food that the best network missed, on average. Its score is that,
/// below 0.
fn missing(milestone: &Milestone) -> f64 {
    (-milestone.best_score).max(0.0)
}

/// Step 3: how much food `network` finds in each of `count` new episodes.
fn check(network: &Creature, count: u32) -> Result<Vec<u32>, Box<dyn Error>> {
    let mut game = Snake::new(ALL);
    let played = (0..count).map(|seed| {
        play(&mut game, network, CHECKS + seed)?;
        Ok(game.eaten)
    });
    played.collect()
}

/// How the best network of the generation got better.
fn chart(milestones: &[Milestone]) -> Result<String, Box<dyn Error>> {
    // A log scale has no place for 0.
    let points = milestones
        .iter()
        .map(|at| (at.generation as usize, missing(at).max(0.01)));
    let points: Vec<_> = points.collect();
    let chart = LineChart {
        title: "Snake: how the networks learned to find food",
        across: "generation",
        up: "share of the food that the best network missed",
        lines: &[Line {
            name: "best network",
            colour: "#1f77b4",
            points: &points,
        }],
    };
    chart.svg()
}

/// A film of an episode.
fn film(boards: &[Board]) -> String {
    /// A cell is this wide.
    const CELL: i32 = 26;

    let place = |[right, down]: [i32; 2]| {
        let middle = |at: i32| at * CELL + CELL / 2;
        format!("{},{}", 24 + middle(right), 36 + middle(down))
    };
    let longest = boards.iter().map(|board| board.snake.len());
    let longest = longest.max().unwrap_or(0);
    // Every line has as many points. A shorter snake ends with some at its tail.
    let snake = |board: &Board| {
        let tail = board.snake.back().copied();
        let cells = board.snake.iter().copied().chain(tail.into_iter().cycle());
        let points: Vec<_> = cells.take(longest).map(place).collect();
        points.join(" ")
    };
    // A line with round ends from a point to itself is a dot.
    let dot = |cell| format!("{0} {0}", place(cell));
    let head = |board: &Board| dot(board.snake[0]);
    let food = |board: &Board| dot(board.food);

    let steps = boards.len() - 1;
    let eaten = boards[steps].snake.len() - boards[0].snake.len();
    let film = Film {
        title: "Snake: the champion at work",
        about: "A snake goes from one piece of food to the next on a board, and grows \
                with each.",
        note: &format!("{eaten} pieces of food in {steps} steps"),
        width: 360,
        height: 380,
        seconds: 20,
    };
    let board = SIDE * CELL;
    let mut shapes = format!(
        "  <rect x=\"24\" y=\"36\" width=\"{board}\" height=\"{board}\" fill=\"#eef3ee\" stroke=\"#33691e\"/>\n"
    );
    let first = &boards[0];
    let lines = [
        (
            20,
            "#27ae60",
            snake(first),
            film.jump("points", boards.iter().map(snake)),
        ),
        (
            20,
            "#145a32",
            head(first),
            film.jump("points", boards.iter().map(head)),
        ),
        (
            16,
            "#e74c3c",
            food(first),
            film.jump("points", boards.iter().map(food)),
        ),
    ];
    for (wide, colour, points, moves) in lines {
        shapes += &format!(
            "  <polyline points=\"{points}\" fill=\"none\" stroke=\"{colour}\" stroke-width=\"{wide}\" stroke-linecap=\"round\" stroke-linejoin=\"round\">{moves}</polyline>\n"
        );
    }
    film.svg(&shapes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use neat_ai_examples::seeds::seeds;

    #[test]
    fn networks_learn_to_find_food() {
        // One that gets stuck gives way to the next seed.
        let options = OPTIONS.replace("\"statistics\"", "\"iterations\": 200, \"statistics\"");
        let mut runs = seeds(&options).map(|options| learn(&options).expect("a champion"));
        let eats = |run: &Learned| run.milestones.last().is_some_and(|it| missing(it) <= 0.25);
        let Learned {
            champion,
            milestones,
        } = runs.find(eats).expect("a run that learns it");
        // At random they find next to nothing.
        assert!(missing(&milestones[0]) > 0.8, "{milestones:?}");
        // What the champion learned holds for new episodes too.
        let eaten = check(&champion, 200).expect("it plays");
        let mean = f64::from(eaten.iter().sum::<u32>()) / 200.0;
        assert!(mean > 10.0, "{mean}");

        let chart = chart(&milestones).expect("a chart");
        assert!(chart.contains("best network"));
    }

    #[test]
    fn a_film_shows_the_snake_grow() {
        let board = |snake: &[[i32; 2]], food| Board {
            snake: snake.iter().copied().collect(),
            heading: [1, 0],
            food,
        };
        let short = board(&[[1, 0], [0, 0]], [2, 0]);
        let long = board(&[[2, 0], [1, 0], [0, 0]], [11, 11]);
        let svg = film(&[short, long]);
        assert!(svg.contains(">1 pieces of food in 1 steps<"), "{svg}");
        let snake = r#"values="63,49 37,49 37,49;89,49 63,49 37,49""#;
        assert!(svg.contains(snake), "{svg}");
        assert!(svg.contains(r#"values="89,49 89,49;323,335 323,335""#));
    }
}
