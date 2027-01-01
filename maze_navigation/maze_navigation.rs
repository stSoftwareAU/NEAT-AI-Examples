//! # Maze Navigation: has it learned the maze, or how to walk through mazes?
//!
//! A network walks through a maze, and sees no more than the walls next to it and where the
//! goal is. One network learns in a single maze, and one in thirty. Both come to walk through
//! the mazes that they learned in. Then both are put into a thousand mazes that they have
//! never been in.
//!
//! 1. **The mazes** and the game are in `maze.rs`. NEAT-AI plays anything that is an
//!    `Environment`.
//! 2. **Evolve** twice, with everything the same but the mazes.
//! 3. **Check** both champions in new mazes, and look at what the better one does.
//! 4. **Draw** how the networks got better, and a film of both champions in the same maze.
//!
//! Run it with `cargo run --release --example maze_navigation`.

mod maze;

use std::error::Error;
use std::fs;
use std::path::Path;

use maze::{GOAL, MOST_STEPS, Maze, Mazes, SIDE, START, Walk, highest};
use neat_ai::episodes::{End, Player, play};
use neat_ai::evolve::events::{Happening, Milestone, Note};
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::Creature;
use neat_ai::random::Numbers;
use neat_ai_examples::film::Film;
use neat_ai_examples::grid::Cell;
use neat_ai_examples::line_chart::{Line, LineChart};

/// How to evolve. `cart_pole` explains the options.
///
/// With `fixedSeedSet` the thirty episodes, and so the mazes, are the same in every
/// generation. The target is that the best network reaches the goal in all of them.
const OPTIONS: &str = r#"{
    "seed": 6,
    "populationSize": 60,
    "mutationRate": 0.8,
    "episodesPerCreature": 30,
    "fixedSeedSet": true,
    "targetError": 0.0005,
    "timeoutMinutes": 5,
    "statistics": true
}"#;

/// The single maze.
const SINGLE: Mazes = Mazes::One(6);

/// The seeds of the new mazes start here.
const CHECKS: u32 = 1_000_000;

/// What an evolution came to.
struct Learned {
    name: &'static str,
    champion: Creature,
    milestones: Vec<Milestone>,
}

fn main() -> Result<(), Box<dyn Error>> {
    println!("🗺️ Maze Navigation: has it learned the maze, or how to walk through mazes?\n");
    let both = [
        learn("one maze", SINGLE, OPTIONS)?,
        learn("thirty mazes", Mazes::Many, OPTIONS)?,
    ];

    println!("Learned in     Generations   Reaches the goal of 1000 new mazes");
    for learned in &both {
        let reached = check(&learned.champion, 1000)?;
        let last = learned.milestones.last();
        let last = last.ok_or("no generation was complete")?;
        println!(
            "{:<12}   {:>11}   {:>7}",
            learned.name,
            last.generation,
            reached.len()
        );
    }

    let champion = &both[1].champion;
    println!("\nWhat the one from thirty mazes does, in {AROUND} directions of the goal:");
    println!("Wall on the left   ahead   on the right   Goes left   on   right   back");
    for (walls, goes) in habits(champion)? {
        let [left, ahead, right] = walls.map(|wall| if wall { "yes" } else { "-" });
        let [to_left, on, to_right, back] = goes;
        println!(
            "{left:>16}   {ahead:>5}   {right:>12}   {to_left:>9}   {on:>2}   {to_right:>5}   {back:>4}"
        );
    }
    let steps = check(champion, 1000)?;
    let mean = f64::from(steps.iter().sum::<u32>()) / steps.len().max(1) as f64;
    println!("It needs {mean:.0} steps to the goal on average.");

    let folder = Path::new(".maze-navigation");
    fs::create_dir_all(folder)?;
    for (learned, file) in both.iter().zip(["one.json", "thirty.json"]) {
        fs::write(folder.join(file), learned.champion.to_json()?)?;
    }
    fs::write(folder.join("progress.svg"), chart(&both)?)?;
    let mut walks = Vec::new();
    for learned in &both {
        let mut walk = Walk::new(Mazes::Many);
        play(&mut walk, &learned.champion, CHECKS)?;
        walks.push((learned.name, walk.seen));
    }
    fs::write(folder.join("film.svg"), film(&Maze::new(CHECKS), &walks))?;
    println!(
        "\nBoth champions, a chart and a film of them are in {}.",
        folder.display()
    );
    Ok(())
}

/// Step 2.
fn learn(name: &'static str, mazes: Mazes, options: &str) -> Result<Learned, Box<dyn Error>> {
    // Five inputs, four outputs, no hidden neurons, and random weights.
    let numbers = Numbers::new(Some(6));
    let first = Creature::new(5, 4, &mut || numbers.next())?;

    // NEAT-AI makes a game of its own for each thread.
    let judge = Judge::Episodes(Player::of(move || Walk::new(mazes)));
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
        name,
        champion: Creature::clone(&champion),
        milestones,
    })
}

/// Step 3: in how many steps `network` reaches the goals of `count` new mazes. A maze whose
/// goal it doesn't reach is not in the list.
fn check(network: &Creature, count: u32) -> Result<Vec<u32>, Box<dyn Error>> {
    let mut walk = Walk::new(Mazes::Many);
    let mut reached = Vec::new();
    for seed in 0..count {
        let episode = play(&mut walk, network, CHECKS + seed)?;
        if matches!(episode.end, End::Terminated) {
            reached.push(episode.trial.steps);
        }
    }
    Ok(reached)
}

/// In how many directions of the goal a network says where it goes.
const AROUND: usize = 16;

/// Whether there is a wall on the left, ahead and on the right, and in how many directions
/// of the goal the network then goes left, on, right and back.
type Habit = ([bool; 3], [usize; 4]);

/// What `network` does next to each kind of walls.
fn habits(network: &Creature) -> Result<Vec<Habit>, Box<dyn Error>> {
    let walls = (0..8).map(|at| [at & 4 != 0, at & 2 != 0, at & 1 != 0]);
    let habits = walls.map(|walls| {
        let mut goes = [0; 4];
        for at in 0..AROUND {
            let turn = std::f32::consts::TAU * (at as f32 + 0.5) / AROUND as f32;
            let (right, ahead) = turn.sin_cos();
            let whole = right.abs() + ahead.abs();
            let [a, b, c] = walls.map(|wall| f32::from(u8::from(wall)));
            let output = network.activate(&[a, b, c, ahead / whole, right / whole])?;
            goes[highest(&output)] += 1;
        }
        Ok((walls, goes))
    });
    habits.collect()
}

/// The share of the way to the goal that the best network missed, on average. Its score is
/// that, below 0.
fn missing(milestone: &Milestone) -> f64 {
    (-milestone.best_score).max(0.0)
}

/// How the best networks got better, in the mazes that they learned in.
fn chart(both: &[Learned]) -> Result<String, Box<dyn Error>> {
    let points = |learned: &Learned| {
        // A log scale has no place for 0.
        let milestones = learned.milestones.iter();
        let points = milestones.map(|at| (at.generation as usize, missing(at).max(0.01)));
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
        title: "Maze Navigation: how the networks learned",
        across: "generation",
        up: "share of the way that the best network missed",
        lines: &lines,
    };
    chart.svg()
}

/// A film of walks through the same maze, next to each other.
fn film(maze: &Maze, walks: &[(&str, Vec<Cell>)]) -> String {
    /// A cell is this wide.
    const CELL: i32 = 20;
    /// A maze, and the space to the next one.
    const WIDE: i32 = SIDE * CELL + 24;

    let longest = walks.iter().map(|(_, cells)| cells.len() - 1).max();
    let longest = longest.unwrap_or(0);
    let film = Film {
        title: "Maze Navigation: two champions in a maze that is new to both",
        about: "Two walks through the same maze, next to each other. The line behind each \
                walker is the way that it has come.",
        note: "a maze that is new to both",
        width: (24 + WIDE * walks.len() as i32) as u32,
        height: (SIDE * CELL + 90) as u32,
        seconds: 15,
    };
    let middle = |at: i32| at * CELL + CELL / 2;

    let mut shapes = String::new();
    for ((name, cells), left) in walks.iter().zip((24..).step_by(WIDE as usize)) {
        shapes += &format!("  <g transform=\"translate({left},56)\">\n");
        let reached = match cells.last() {
            Some(&GOAL) => format!("reaches the goal in {} steps", cells.len() - 1),
            _ => format!("not there after {MOST_STEPS} steps"),
        };
        shapes += &format!(
            "  <text y=\"-8\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#444\">learned in {name}: {reached}</text>\n"
        );
        let side = SIDE * CELL;
        shapes += &format!("  <rect width=\"{side}\" height=\"{side}\" fill=\"#455a64\"/>\n");
        let all = (0..SIDE * SIDE).map(|at| [at % SIDE, at / SIDE]);
        for [right, down] in all.filter(|&cell| maze.is_open(cell)) {
            let colour = match [right, down] {
                START => "#bbdefb",
                GOAL => "#a5d6a7",
                _ => "#fafafa",
            };
            shapes += &format!(
                "  <rect x=\"{}\" y=\"{}\" width=\"{CELL}\" height=\"{CELL}\" fill=\"{colour}\"/>\n",
                right * CELL,
                down * CELL
            );
        }

        // The line is as long as the way, and the part that is still to come is left out.
        let way: Vec<_> = cells
            .iter()
            .map(|&[right, down]| format!("{},{}", middle(right), middle(down)))
            .collect();
        let mut to_come: Vec<_> = cells
            .windows(2)
            .rev()
            .scan(0, |sum, at| {
                *sum += if at[0] == at[1] { 0 } else { CELL };
                Some(*sum)
            })
            .collect();
        to_come.reverse();
        let length = to_come.first().copied().unwrap_or(0);
        // Who is at the goal stays there.
        let rest = std::iter::repeat(0);
        let to_come = to_come.into_iter().chain(rest).take(longest + 1);
        let end = cells[cells.len() - 1];
        let stays = cells.iter().copied().chain(std::iter::repeat(end));
        let places: Vec<_> = stays.take(longest + 1).collect();
        let along = |axis: usize| places.iter().map(move |cell| f64::from(middle(cell[axis])));
        shapes += &format!(
            "  <polyline points=\"{}\" fill=\"none\" stroke=\"#f5a623\" stroke-width=\"5\" stroke-linejoin=\"round\" stroke-dasharray=\"{length}\" stroke-dashoffset=\"0\">{}</polyline>\n",
            way.join(" "),
            film.glide("stroke-dashoffset", to_come.map(f64::from))
        );
        shapes += &format!(
            "  <circle cx=\"{}\" cy=\"{}\" r=\"7\" fill=\"#c0392b\">{}{}</circle>\n  </g>\n",
            middle(START[0]),
            middle(START[1]),
            film.glide("cx", along(0)),
            film.glide("cy", along(1))
        );
    }
    film.svg(&shapes)
}

#[cfg(test)]
mod tests {
    use super::*;
    use neat_ai_examples::seeds::seeds;

    /// Which runs find something depends on the processor, in the last digits of some
    /// numbers. So this takes the first of ten seeds that leads to every goal, and whose
    /// champion `is_good`.
    fn learned(name: &'static str, mazes: Mazes, is_good: fn(&Creature) -> bool) -> Learned {
        let options = OPTIONS.replace("\"statistics\"", "\"iterations\": 100, \"statistics\"");
        let missed = |run: &Learned| run.milestones.last().map_or(1.0, missing);
        seeds(&options)
            .map(|options| learn(name, mazes, &options).expect("a champion"))
            .find(|run| missed(run) < 0.001 && is_good(&run.champion))
            .expect("a run that leads to every goal")
    }

    /// Whether it takes the way ahead in more than half of the cells with no other way on.
    fn walks_on(champion: &Creature) -> bool {
        let habits = habits(champion).expect("habits");
        assert_eq!(habits[5].0, [true, false, true]);
        habits[5].1[1] > AROUND / 2
    }

    #[test]
    fn only_many_mazes_teach_how_to_walk_through_mazes() {
        let one = learned("one maze", SINGLE, |_| true);
        let many = learned("thirty mazes", Mazes::Many, walks_on);
        for learned in [&one, &many] {
            // At random they get nowhere.
            assert!(missing(&learned.milestones[0]) > 0.5, "{}", learned.name);
        }
        // Both reach the goals of their own mazes. That says nothing about other ones.
        let reached = |learned: &Learned| {
            let steps = check(&learned.champion, 200).expect("it walks");
            steps.len()
        };
        assert!(reached(&one) < 150, "{}", reached(&one));
        assert!(reached(&many) > 150, "{}", reached(&many));

        // Each kind of cell is tried with the goal at every place around it.
        let habits = habits(&many.champion).expect("habits");
        assert!(
            habits
                .iter()
                .all(|(_, goes)| goes.iter().sum::<usize>() == AROUND)
        );

        let chart = chart(&[one, many]).expect("a chart");
        assert!(chart.contains("one maze") && chart.contains("thirty mazes"));
    }

    #[test]
    fn a_film_shows_every_walk() {
        let maze = Maze::new(1);
        let walks = [
            ("one maze", vec![START, [2, 1], [2, 1], START]),
            ("thirty mazes", vec![[GOAL[0], GOAL[1] - 1], GOAL]),
        ];
        let svg = film(&maze, &walks);
        assert!(
            svg.contains("learned in one maze: not there after 200 steps"),
            "{svg}"
        );
        assert!(svg.contains("learned in thirty mazes: reaches the goal in 1 steps"));
        // Standing still adds nothing to the line, and who has arrived stays.
        assert!(svg.contains(r#"values="40;20;20;0""#), "{svg}");
        assert!(svg.contains(r#"values="20;0;0;0""#), "{svg}");
        assert!(svg.contains(r#"values="210;230;230;230""#), "{svg}");
    }
}
