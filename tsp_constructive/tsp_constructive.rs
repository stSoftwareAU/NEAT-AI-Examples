//! # TSP Constructive: one network that judges every city
//!
//! A salesperson has to get to every city of a map once and home again, on a short tour. It
//! is easy to always go to the nearest city that is left, and that leaves some far ones for
//! the end. Here a network decides which city is next. It looks at one city at a time and
//! says how good it would be, so it works for any map with any number of cities.
//!
//! 1. **The game** is in `trip.rs`: planning a tour on a random map. The maps are in
//!    `common/cities.rs`.
//! 2. **Evolve** a network that plans short tours on many small maps.
//! 3. **Check** it on new maps, on bigger ones, and on two real ones that people have
//!    compared their tours on for decades.
//! 4. **Ask** it what it goes by.
//! 5. **Draw** a film of two tours.
//!
//! Run it with `cargo run --release --example tsp_constructive`.

mod trip;

use std::error::Error;
use std::fs;
use std::path::Path;

use neat_ai::episodes::{Player, play};
use neat_ai::evolve::events::{Happening, Milestone, Note};
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai::neat_core::Creature;
use neat_ai::random::Numbers;
use neat_ai_examples::cities::Map;
use neat_ai_examples::film::Film;
use trip::{INPUTS, Maps, Trip};

/// How to evolve. `cart_pole` explains the options.
///
/// Nobody knows how short the tours can get, so there is no target. It is over after so
/// many generations.
const OPTIONS: &str = r#"{
    "seed": 18,
    "populationSize": 60,
    "mutationRate": 0.8,
    "episodesPerCreature": 20,
    "iterations": 200,
    "timeoutMinutes": 5,
    "statistics": true
}"#;

/// A map, and a tour through its cities.
type Planned = (Map, Vec<usize>);

/// The seeds of the new maps start here.
const CHECKS: u32 = 1_000_000;

fn main() -> Result<(), Box<dyn Error>> {
    println!("📍 TSP Constructive: one network that judges every city\n");
    let (champion, milestones) = learn(18, OPTIONS)?;
    for at in &milestones {
        println!(
            "Generation {:>3}: the best tours have {:.2} times the length of those to the nearest city",
            at.generation,
            share(at)
        );
    }

    let small = on_new_maps(&champion, 12, 1000)?;
    println!("\nThe tours are longer than the shortest one by");
    println!("                         always the nearest   the network");
    let shortest: f64 = small.iter().map(|(map, _)| map.shortest()).sum();
    let [plain, learned] = both(&small);
    let more = |length: f64, shortest: f64| (length / shortest - 1.0) * 100.0;
    println!(
        "1000 new maps, 12 cities {:>17.1}% {:>12.1}%",
        more(plain, shortest),
        more(learned, shortest)
    );
    let published = [
        ("Burma, 14 cities", Map::burma(), 3323.0),
        ("Ulysses, 22 cities", Map::ulysses(), 7013.0),
    ];
    for (name, map, shortest) in &published {
        let plain = map.length(&map.always_the_nearest(0));
        let learned = map.length(&tour(&champion, map, 0)?);
        println!(
            "{name:<24} {:>17.1}% {:>12.1}%",
            more(plain, *shortest),
            more(learned, *shortest)
        );
    }
    for cities in [30, 100] {
        let [plain, learned] = both(&on_new_maps(&champion, cities, 50)?);
        println!(
            "On maps of {cities} cities, its tours are {:.1}% shorter than those to the nearest.",
            (1.0 - learned / plain) * 100.0
        );
    }

    let [from_start, from_others] = goes_by(&champion)?;
    println!("\nWhat it goes by: it takes a detour of");
    println!("{from_start:.2} for a city that is 1 further from the start, and");
    println!("{from_others:.2} for a city that is 1 further from the others that are left.");

    let folder = Path::new(".tsp-constructive");
    fs::create_dir_all(folder)?;
    fs::write(folder.join("champion.json"), champion.to_json()?)?;
    let [_, (_, map, _)] = &published;
    let tours = [
        ("always the nearest", map.always_the_nearest(0)),
        ("the network", tour(&champion, map, 0)?),
    ];
    fs::write(folder.join("film.svg"), film(map, &tours))?;
    println!(
        "\nThe champion and a film of two tours are in {}.",
        folder.display()
    );
    Ok(())
}

/// Step 2: evolves a network that plans short tours.
fn learn(seed: u32, options: &str) -> Result<(Creature, Vec<Milestone>), Box<dyn Error>> {
    // Three inputs, one output, no hidden neurons, and random weights.
    let numbers = Numbers::new(Some(seed));
    let first = Creature::new(INPUTS, 1, &mut || numbers.next())?;

    // NEAT-AI makes a game of its own for each thread.
    let judge = Judge::Episodes(Player::of(|| Trip::new(Maps::Small)));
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
    Ok((Creature::clone(&champion), milestones))
}

/// The network's tour through the cities of `map`, from `start`.
fn tour(network: &Creature, map: &Map, start: u32) -> Result<Vec<usize>, Box<dyn Error>> {
    let mut trip = Trip::new(Maps::This(map.clone()));
    play(&mut trip, network, start)?;
    Ok(trip.tour)
}

/// Step 3: `count` new maps, and the network's tour on each.
fn on_new_maps(
    network: &Creature,
    cities: usize,
    count: u32,
) -> Result<Vec<Planned>, Box<dyn Error>> {
    let mut trip = Trip::new(Maps::Random(cities));
    let mut planned = Vec::new();
    for seed in 0..count {
        play(&mut trip, network, CHECKS + seed)?;
        planned.push((trip.map.clone(), trip.tour.clone()));
    }
    Ok(planned)
}

/// How long all the tours are together: of who always goes to the nearest city, and of the
/// network.
fn both(planned: &[Planned]) -> [f64; 2] {
    let plain = planned
        .iter()
        .map(|(map, _)| map.length(&map.always_the_nearest(0)));
    let learned = planned.iter().map(|(map, tour)| map.length(tour));
    [plain.sum(), learned.sum()]
}

/// Step 4: how much further it would go for a city that is 1 further from the start, and
/// for one that is 1 further from the others.
fn goes_by(network: &Creature) -> Result<[f64; 2], Box<dyn Error>> {
    // How much better its answer gets where one of the distances is a little longer.
    let better = |which: usize| -> Result<f64, Box<dyn Error>> {
        let answer = |longer: f32| {
            let mut distances = [1.5, 3.0, 3.0];
            distances[which] += longer;
            network.activate(&distances)
        };
        Ok(f64::from(answer(0.1)?[0]) - f64::from(answer(-0.1)?[0]))
    };
    let worse = -better(0)?;
    Ok([better(1)? / worse, better(2)? / worse])
}

/// How long the tours of the best network are, as a share of those to the nearest city. Its
/// score is that, below 0.
fn share(milestone: &Milestone) -> f64 {
    -milestone.best_score
}

/// A film of tours through the same cities, next to each other.
fn film(map: &Map, tours: &[(&str, Vec<usize>)]) -> String {
    /// A map is this wide and this high.
    const WIDE: f64 = 400.0;
    const HIGH: f64 = 240.0;

    let film = Film {
        title: "TSP Constructive: two tours through the same cities",
        about: "Two tours through the places that Ulysses went to, next to each other. Each \
                goes from city to city, and home again at the end.",
        note: "22 places around the Mediterranean",
        width: (tours.len() as f64 * (WIDE + 30.0) + 30.0) as u32,
        height: (HIGH + 110.0) as u32,
        seconds: 12,
    };
    // From the places to the picture, as far up as across.
    let axis = |axis: usize| map.places.iter().map(move |place| place[axis]);
    let least = [0, 1].map(|at| axis(at).fold(f64::INFINITY, f64::min));
    let most = [0, 1].map(|at| axis(at).fold(f64::NEG_INFINITY, f64::max));
    let scale = (WIDE / (most[0] - least[0])).min(HIGH / (most[1] - least[1]));
    let place = |city: usize| {
        let [right, up] = map.places[city];
        [(right - least[0]) * scale, (most[1] - up) * scale]
    };

    let mut shapes = String::new();
    for (at, (name, tour)) in tours.iter().enumerate() {
        let left = 30.0 + at as f64 * (WIDE + 30.0);
        shapes += &format!(
            "  <g transform=\"translate({left},70)\">\n  <text y=\"-20\" font-family=\"sans-serif\" font-size=\"12\" fill=\"#444\">{name}: {:.0} km</text>\n",
            map.length(tour)
        );
        // The line is as long as the tour, and the part that is still to come is left out.
        let home = tour.iter().chain(&tour[..1]);
        let way: Vec<_> = home.map(|&city| place(city)).collect();
        let steps = way
            .windows(2)
            .map(|at| (at[1][0] - at[0][0]).hypot(at[1][1] - at[0][1]));
        let steps: Vec<_> = steps.collect();
        let whole: f64 = steps.iter().sum();
        let to_come = steps.iter().scan(whole, |left, step| {
            *left -= step;
            Some(left.max(0.0))
        });
        let corners: Vec<_> = way.iter().map(|[x, y]| format!("{x:.1},{y:.1}")).collect();
        shapes += &format!(
            "  <polyline points=\"{}\" fill=\"none\" stroke=\"#4a90d9\" stroke-width=\"2\" stroke-linejoin=\"round\" stroke-dasharray=\"{whole:.1}\" stroke-dashoffset=\"0\">{}</polyline>\n",
            corners.join(" "),
            film.glide("stroke-dashoffset", std::iter::once(whole).chain(to_come))
        );
        for city in tour {
            let [x, y] = place(*city);
            let colour = if *city == tour[0] {
                "#c0392b"
            } else {
                "#37474f"
            };
            shapes +=
                &format!("  <circle cx=\"{x:.1}\" cy=\"{y:.1}\" r=\"4\" fill=\"{colour}\"/>\n");
        }
        shapes += "  </g>\n";
    }
    film.svg(&shapes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Which runs find something depends on the processor, in the last digits of some
    /// numbers. So this takes the first of ten short runs that gets well below the tours to
    /// the nearest city.
    fn learned() -> (Creature, Vec<Milestone>) {
        let options = OPTIONS.replace("200", "40");
        let mut runs = (1..11).map(|seed| learn(seed, &options).expect("a champion"));
        runs.find(|(_, milestones)| milestones.last().is_some_and(|last| share(last) < 0.9))
            .expect("a run that learned")
    }

    #[test]
    fn it_learns_a_rule_for_maps_that_it_never_saw() {
        let (champion, milestones) = learned();
        assert!(
            share(&milestones[0]) > share(&milestones[milestones.len() - 1]),
            "it has nothing to learn"
        );
        let [plain, learned] = both(&on_new_maps(&champion, 12, 200).expect("tours"));
        assert!(learned < 0.97 * plain, "{learned} {plain}");
    }

    /// A network that answers with a sum of its three inputs, each times its weight.
    fn judge(weights: [f64; INPUTS]) -> Creature {
        let numbers = Numbers::new(Some(1));
        let mut network = Creature::new(INPUTS, 1, &mut || numbers.next()).expect("a network");
        let mut structure = network.export();
        structure.neurons[0].squash = Some("IDENTITY".into());
        for (synapse, weight) in structure.synapses.iter_mut().zip(weights) {
            synapse.weight = weight;
        }
        network.replace_structure(structure);
        network
    }

    #[test]
    fn a_tour_follows_what_the_network_says() {
        let nearest = judge([-1.0, 0.0, 0.0]);
        let map = Map::burma();
        for start in [0, 5] {
            let planned = tour(&nearest, &map, start).expect("a tour");
            assert_eq!(planned, map.always_the_nearest(start as usize));
        }
        let planned = on_new_maps(&nearest, 20, 3).expect("tours");
        let [plain, learned] = both(&planned);
        assert_eq!(plain, learned);
        assert!(planned.iter().all(|(map, _)| map.cities() == 20));
    }

    #[test]
    fn what_it_goes_by_is_in_distances() {
        let [from_start, from_others] = goes_by(&judge([-2.0, 1.0, 0.5])).expect("a rule");
        assert!((from_start - 0.5).abs() < 0.001, "{from_start}");
        assert!((from_others - 0.25).abs() < 0.001, "{from_others}");
    }

    #[test]
    fn a_film_draws_each_tour_to_its_end() {
        let map = Map::burma();
        let tours = [("one", vec![0, 1, 2]), ("other", (0..14).collect())];
        let svg = film(&map, &tours);
        assert!(svg.contains(">one: ") && svg.contains(">other: "), "{svg}");
        assert_eq!(svg.matches("<polyline").count(), 2);
        assert_eq!(svg.matches("<circle").count(), 17);
        // Nothing of a tour is left out at the end.
        assert_eq!(svg.matches(";0\"").count(), 2, "{svg}");
    }
}
