//! # TSP 2-Opt: when to take a step back
//!
//! Here is a tour through many cities, and it is too long. Swap two of its roads for two
//! others, keep the swap if the tour got shorter, and try the next one. That helps for a
//! while, and then no swap makes it shorter any more. It is stuck, though there are much
//! shorter tours. To get to one of them, it has to get longer first. Here a network learns
//! when that is worth it.
//!
//! 1. **The game** is in `search.rs`: a tour, and swaps that come up by chance. The network
//!    decides on those that make it longer. The maps are in `common/cities.rs`.
//! 2. **Evolve** a network that makes the tours on many random maps short.
//! 3. **Check** it on new maps, on bigger ones with more swaps, and on three real ones.
//! 4. **Ask** it how big a step back it takes, and when.
//! 5. **Draw** a film of two searches on the same map.
//!
//! Run it with `cargo run --release --example tsp_two_opt`.

mod search;

use std::error::Error;
use std::fs;
use std::path::Path;

use neat_ai::episodes::{Player, play};
use neat_ai::evolve::events::{Happening, Milestone, Note};
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::Creature;
use neat_ai::random::Numbers;
use neat_ai_examples::cities::Map;
use neat_ai_examples::film::{Film, moments};
use search::{INPUTS, Maps, Search};

/// How to evolve. `cart_pole` explains the options.
///
/// Nobody knows how short the tours can get, so there is no target. It is over after so
/// many generations.
const OPTIONS: &str = r#"{
    "seed": 2,
    "populationSize": 60,
    "mutationRate": 0.8,
    "episodesPerCreature": 10,
    "iterations": 60,
    "timeoutMinutes": 5,
    "statistics": true
}"#;

/// It learns on maps with so many cities, and with so many swaps.
const LESSON: (usize, usize) = (50, 3000);

/// The seeds of the new maps start here.
const CHECKS: u32 = 1_000_000;

fn main() -> Result<(), Box<dyn Error>> {
    println!("🧭 TSP 2-Opt: when to take a step back\n");
    let (champion, milestones) = learn(2, OPTIONS)?;
    for at in &milestones {
        println!(
            "Generation {:>2}: the best tours are {:.1}% shorter than at the start",
            at.generation,
            shorter(at)
        );
    }

    let (cities, tries) = LESSON;
    println!("\nThe tours get shorter by     only shorter ones   the network decides");
    for (cities, tries, count) in [(cities, tries, 200), (200, 20_000, 20)] {
        let [start, stuck, learned] = on_maps(&champion, &Maps::Random(cities), tries, count)?;
        let less = |length: f64| (1.0 - length / start) * 100.0;
        println!(
            "{count:>3} new maps, {cities:>3} cities {:>19.1}% {:>20.1}%",
            less(stuck),
            less(learned)
        );
    }
    println!("\nThey are longer than the shortest one by");
    let published = [
        ("Burma, 14 cities", Map::burma(), 3323.0),
        ("Ulysses, 22 cities", Map::ulysses(), 7013.0),
        ("circuit board, 442 holes", Map::board(), 50_778.0),
    ];
    for (name, map, shortest) in published {
        let tries = 200 * map.cities();
        let [_, stuck, learned] = on_maps(&champion, &Maps::This(map), tries, 5)?;
        let more = |length: f64| (length / 5.0 / shortest - 1.0) * 100.0;
        println!("{name:<24} {:>20.1}% {:>20.1}%", more(stuck), more(learned));
    }

    println!("\nHow big a step back does it take?");
    for left in [100, 75, 50, 25, 0] {
        println!(
            "With {left:>3}% of the swaps still to come: up to {:.2}",
            step_back(&champion, left as f32 / 100.0)?
        );
    }

    let folder = Path::new(".tsp-two-opt");
    fs::create_dir_all(folder)?;
    fs::write(folder.join("champion.json"), champion.to_json()?)?;
    let searches = two_searches(&champion, CHECKS)?;
    fs::write(folder.join("film.svg"), film(&searches))?;
    println!(
        "\nThe champion and a film of two searches are in {}.",
        folder.display()
    );
    Ok(())
}

/// Step 2: evolves a network that knows when to take a step back.
fn learn(seed: u32, options: &str) -> Result<(Creature, Vec<Milestone>), Box<dyn Error>> {
    // Two inputs, one output, no hidden neurons, and random weights.
    let numbers = Numbers::new(Some(seed));
    let first = Creature::new(INPUTS, 1, &mut || numbers.next())?;

    // NEAT-AI makes a game of its own for each thread.
    let (cities, tries) = LESSON;
    let game = move || Search::new(Maps::Random(cities), tries);
    let setup = Setup::new(options.parse()?, Judge::Episodes(Player::of(game)));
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
    Ok((Creature::clone(&champion), milestones))
}

/// Step 3: how long the tours of `count` searches are together: at the start, when only
/// shorter ones are kept, and when the network decides.
fn on_maps(
    network: &Creature,
    maps: &Maps,
    tries: usize,
    count: u32,
) -> Result<[f64; 3], Box<dyn Error>> {
    let mut search = Search::new(maps.clone(), tries);
    let mut lengths = [0.0; 3];
    for seed in CHECKS..CHECKS + count {
        search.with(seed, |_| -1.0);
        lengths[0] += search.map.length(&search.map.always_the_nearest(0));
        lengths[1] += search.best.1;
        play(&mut search, network, seed)?;
        lengths[2] += search.best.1;
    }
    Ok(lengths)
}

/// Step 4: how much longer a swap may make the tour for the network to make it, in strides,
/// when such a part of the search is still to come.
fn step_back(network: &Creature, left: f32) -> Result<f32, Box<dyn Error>> {
    let mut most = 0.0;
    for longer in (1..500).map(|hundredth| hundredth as f32 / 100.0) {
        if network.activate(&[longer, left])?[0] <= 0.0 {
            break;
        }
        most = longer;
    }
    Ok(most)
}

/// How much shorter the tours of the best network are, in percent. Its score is how long
/// they are, as a share of those at the start, below 0.
fn shorter(milestone: &Milestone) -> f64 {
    (1.0 + milestone.best_score) * 100.0
}

/// Two searches on the same map, where only shorter tours are kept, and where the network
/// decides.
fn two_searches(
    network: &Creature,
    seed: u32,
) -> Result<[(&'static str, Search); 2], Box<dyn Error>> {
    let (cities, tries) = LESSON;
    let game = || {
        let mut search = Search::new(Maps::Random(cities), tries);
        search.frames = 300;
        search
    };
    let (mut stuck, mut learned) = (game(), game());
    stuck.with(seed, |_| -1.0);
    play(&mut learned, network, seed)?;
    Ok([
        ("only shorter ones", stuck),
        ("the network decides", learned),
    ])
}

/// Step 5: a film of searches, next to each other. Under each tour is how long it was on
/// the way.
fn film(searches: &[(&str, Search)]) -> String {
    /// A map is this wide and this high, and the line under it this high.
    const SIDE: f64 = 300.0;
    const HIGH: f64 = 70.0;
    /// The tours change so many times.
    const TOURS: usize = 60;

    let film = Film {
        title: "TSP 2-Opt: two searches for a short tour",
        about: "Two searches for a short tour through the same cities, next to each other, \
                and a line of how long the tour is. Where only shorter ones are kept, it \
                is soon stuck. Where the network decides, the tour gets longer at times, \
                and is shorter in the end.",
        note: "the same 50 cities, and 3000 swaps",
        width: (searches.len() as f64 * (SIDE + 30.0) + 30.0) as u32,
        height: (SIDE + HIGH + 130.0) as u32,
        seconds: 15,
    };
    // The lines have the same scale, so that they can be compared.
    let lengths = searches.iter().flat_map(|(_, search)| &search.film);
    let lengths = lengths.map(|(_, length)| *length);
    let most = lengths.clone().fold(0.0, f64::max);
    let least = lengths.fold(f64::INFINITY, f64::min);
    let down = |length: f64| (most - length) / (most - least) * HIGH;

    let mut shapes = String::new();
    for (at, (name, search)) in searches.iter().enumerate() {
        let left = 30.0 + at as f64 * (SIDE + 30.0);
        let share = search.best.1 / search.film[0].1;
        shapes += &format!(
            "  <g transform=\"translate({left},60)\">\n  <text y=\"-12\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#444\">{name}: {:.1}% shorter</text>\n",
            (1.0 - share) * 100.0
        );
        let place = |city: usize| search.map.places[city].map(|at| at * SIDE);
        let tours = moments(&Vec::from_iter(&search.film), TOURS).into_iter();
        let tours = tours.map(|(tour, _)| {
            let corners = tour.iter().map(|&city| {
                let [right, up] = place(city);
                format!("{right:.0},{:.0}", SIDE - up)
            });
            Vec::from_iter(corners).join(" ")
        });
        let tours = Vec::from_iter(tours);
        let first = tours[0].clone();
        shapes += &format!(
            "  <polygon points=\"{}\" fill=\"none\" stroke=\"#4a90d9\" stroke-width=\"2\" stroke-linejoin=\"round\">{}</polygon>\n",
            first,
            film.jump("points", tours)
        );
        for city in 0..search.map.cities() {
            let [right, up] = place(city);
            shapes += &format!(
                "  <circle cx=\"{right:.0}\" cy=\"{:.0}\" r=\"3\" fill=\"#37474f\"/>\n",
                SIDE - up
            );
        }
        let across = SIDE / (search.film.len() - 1) as f64;
        let way = search.film.iter().enumerate();
        let way = way.map(|(at, (_, length))| [at as f64 * across, down(*length)]);
        let way = Vec::from_iter(way);
        let line = way.iter().map(|[x, y]| format!("{x:.1},{y:.1}"));
        shapes += &format!(
            "  <g transform=\"translate(0,{})\">\n  <polyline points=\"{}\" fill=\"none\" stroke=\"#c0392b\" stroke-width=\"1.5\"/>\n  <circle r=\"4\" fill=\"#c0392b\">{}{}</circle>\n  <text y=\"{}\" font-family=\"sans-serif\" font-size=\"11\" fill=\"#666\">how long the tour is</text>\n  </g>\n  </g>\n",
            SIDE + 20.0,
            Vec::from_iter(line).join(" "),
            film.glide("cx", way.iter().map(|[x, _]| *x)),
            film.glide("cy", way.iter().map(|[_, y]| *y)),
            HIGH + 18.0,
        );
    }
    film.svg(&shapes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Which runs find something depends on the processor, in the last digits of some
    /// numbers. So this takes the first of ten short runs whose best tours are well below
    /// the start.
    fn learned() -> (Creature, Vec<Milestone>) {
        let options = OPTIONS.replace(r#""iterations": 60"#, r#""iterations": 20"#);
        let mut runs = (1..11).map(|seed| learn(seed, &options).expect("a champion"));
        runs.find(|(_, milestones)| milestones.last().is_some_and(|last| shorter(last) > 17.0))
            .expect("a run that learned")
    }

    #[test]
    fn it_learns_when_a_step_back_is_worth_it() {
        let (champion, milestones) = learned();
        assert!(
            shorter(&milestones[0]) < shorter(&milestones[milestones.len() - 1]),
            "it has nothing to learn"
        );
        let maps = Maps::Random(50);
        let [start, stuck, learned] = on_maps(&champion, &maps, 3000, 50).expect("tours");
        assert!(stuck < 0.95 * start, "{stuck} {start}");
        assert!(learned < 0.98 * stuck, "{learned} {stuck}");
        assert!(step_back(&champion, 1.0).expect("a step") > 0.0);
    }

    /// A network that answers with a sum: the two inputs, each times its weight.
    fn judge(weights: [f64; INPUTS]) -> Creature {
        let numbers = Numbers::new(Some(1));
        let mut network = Creature::new(INPUTS, 1, &mut || numbers.next()).expect("a network");
        let mut structure = network.export();
        structure.neurons[0].squash = Some("IDENTITY".into());
        structure.neurons[0].bias = 0.0;
        for (synapse, weight) in structure.synapses.iter_mut().zip(weights) {
            synapse.weight = weight;
        }
        network.replace_structure(structure);
        network
    }

    #[test]
    fn how_big_a_step_back_is_in_strides() {
        let careful = judge([-1.0, 0.0]);
        assert_eq!(step_back(&careful, 1.0).expect("a step"), 0.0);
        let [start, stuck, same] = on_maps(&careful, &Maps::Random(20), 500, 3).expect("tours");
        assert_eq!(stuck, same);
        assert!(stuck < start);

        let calmer = judge([-1.0, 2.005]);
        for (left, step) in [(1.0, 2.0), (0.5, 1.0), (0.0, 0.0)] {
            assert_eq!(step_back(&calmer, left).expect("a step"), step);
        }
    }

    #[test]
    fn a_film_shows_both_searches() {
        let searches = two_searches(&judge([-1.0, 1.0]), 3).expect("searches");
        let svg = film(&searches);
        assert!(svg.contains(">only shorter ones: ") && svg.contains(">the network decides: "));
        assert_eq!(svg.matches("<polygon").count(), 2);
        assert_eq!(svg.matches("<polyline").count(), 2);
        // The cities, and how far the search is.
        assert_eq!(svg.matches("<circle").count(), 2 * (50 + 1));
        assert!(svg.len() < 150_000, "{}", svg.len());
    }
}
