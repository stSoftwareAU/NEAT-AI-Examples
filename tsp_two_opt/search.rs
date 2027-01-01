//! Making a tour shorter, one swap at a time, as a game that a network can play.

use neat_ai::episodes::{Environment, Fault, Step};
use neat_ai::random::Numbers;
use neat_ai_examples::cities::Map;

/// The network sees so much of a swap.
pub const INPUTS: usize = 2;

/// A swap goes from a city to one of so many that are nearest to it.
const NEAR: usize = 5;

/// Which map is in an episode.
#[derive(Debug, Clone)]
pub enum Maps {
    /// A random one that follows from the seed, with so many cities.
    Random(usize),
    /// This one. The seed decides which swaps come up.
    This(Map),
}

/// A search for a shorter tour.
///
/// It starts with the tour that always goes to the nearest city. Then it tries swaps that
/// come up by chance. A swap takes two roads out of the tour, and puts it together again
/// with two others. One that makes the tour shorter is always made. Where one makes it
/// longer, or leaves it as long, the network decides. What counts in the end is the
/// shortest tour on the way.
pub struct Search {
    maps: Maps,
    /// How many swaps it tries.
    tries: usize,
    numbers: Numbers,
    pub map: Map,
    /// The cities that are nearest to each one.
    near: Vec<Vec<usize>>,
    tour: Vec<usize>,
    /// Where in the tour each city is.
    places: Vec<usize>,
    length: f64,
    /// The shortest tour so far, and its length.
    pub best: (Vec<usize>, f64),
    /// How many swaps are still to come.
    left: usize,
    /// The swap that the network has to decide on, and how much longer it makes the tour.
    swap: ([usize; 2], f64),
    /// The tour and its length, so many times on the way. This is for a film.
    pub frames: usize,
    pub film: Vec<(Vec<usize>, f64)>,
}

impl Search {
    pub fn new(maps: Maps, tries: usize) -> Self {
        Self {
            maps,
            tries,
            numbers: Numbers::new(Some(0)),
            map: Map::random(0, 3),
            near: Vec::new(),
            tour: Vec::new(),
            places: Vec::new(),
            length: 0.0,
            best: (Vec::new(), 0.0),
            left: 0,
            swap: ([0; 2], 0.0),
            frames: 0,
            film: Vec::new(),
        }
    }

    /// A whole search, with `answer` in place of a network.
    pub fn with(&mut self, seed: u32, answer: impl Fn([f32; INPUTS]) -> f32) {
        let mut more = self.begin(seed);
        while more {
            more = self.decide(answer(self.seen()));
        }
    }

    /// Starts a search, and goes on to the first swap that the network has to decide on.
    /// Says whether there is one.
    fn begin(&mut self, seed: u32) -> bool {
        let map = match &self.maps {
            Maps::Random(cities) => Map::random(seed, *cities),
            Maps::This(map) => map.clone(),
        };
        let cities = 0..map.cities();
        let near = cities.clone().map(|city| {
            let mut others: Vec<_> = cities.clone().filter(|&other| other != city).collect();
            let far = |other| map.distance(city, other);
            others.sort_by(|&one, &other| far(one).total_cmp(&far(other)));
            others.truncate(NEAR);
            others
        });
        self.near = near.collect();
        self.tour = map.always_the_nearest(0);
        self.places = vec![0; map.cities()];
        for (at, &city) in self.tour.iter().enumerate() {
            self.places[city] = at;
        }
        self.length = map.length(&self.tour);
        self.best = (self.tour.clone(), self.length);
        self.map = map;
        // Not the numbers that made the map.
        self.numbers = Numbers::new(Some(!seed));
        self.left = self.tries;
        self.film.clear();
        self.swap = ([0; 2], 0.0);
        self.go_on()
    }

    /// Makes the swap if the network's answer is above 0, and goes on to the next one.
    fn decide(&mut self, answer: f32) -> bool {
        if answer > 0.0 {
            self.make_it();
        }
        self.go_on()
    }

    /// Any number below `below`.
    fn any(&self, below: usize) -> usize {
        (self.numbers.next() * below as f64) as usize
    }

    /// Tries swaps up to the next one that the network has to decide on. Says whether there
    /// is one.
    fn go_on(&mut self) -> bool {
        while self.left > 0 {
            if self.frames > 0 && self.left.is_multiple_of(self.tries / self.frames) {
                self.film.push((self.tour.clone(), self.length));
            }
            self.left -= 1;
            // The new roads are between these two cities, and between the next ones.
            let one = self.any(self.tour.len());
            let other = self.near[one][self.any(self.near[one].len())];
            let mut at = [self.places[one], self.places[other]];
            at.sort_unstable();
            let after = at.map(|at| self.tour[(at + 1) % self.tour.len()]);
            let [from, to] = at.map(|at| self.tour[at]);
            if after[0] == to || after[1] == from {
                // They are next to each other already.
                continue;
            }
            let far = |from, to| self.map.distance(from, to);
            let longer =
                far(from, to) + far(after[0], after[1]) - far(from, after[0]) - far(to, after[1]);
            self.swap = (at, longer);
            if longer >= 0.0 {
                return true;
            }
            self.make_it();
        }
        false
    }

    /// Makes the swap. Between its two new roads, the tour goes the other way round.
    fn make_it(&mut self) {
        let ([from, to], longer) = self.swap;
        self.tour[from + 1..=to].reverse();
        for at in from + 1..=to {
            self.places[self.tour[at]] = at;
        }
        self.length += longer;
        if self.length < self.best.1 {
            self.best = (self.tour.clone(), self.length);
        }
    }

    /// What the network gets to see: how much longer the swap makes the tour, in strides,
    /// and which part of the search is still to come.
    fn seen(&self) -> [f32; INPUTS] {
        let longer = self.swap.1 / self.map.stride;
        [longer as f32, self.left as f32 / self.tries as f32]
    }
}

impl Environment for Search {
    fn observation_len(&self) -> usize {
        INPUTS
    }

    /// The episode ends by itself after the last swap.
    fn max_steps(&self) -> u32 {
        u32::MAX
    }

    fn reset(&mut self, seed: u32, observation: &mut [f32]) -> Result<(), Fault> {
        self.begin(seed);
        observation.copy_from_slice(&self.seen());
        Ok(())
    }

    fn step(&mut self, output: &[f32], observation: &mut [f32]) -> Result<Step, Fault> {
        if self.decide(output[0]) {
            observation.copy_from_slice(&self.seen());
            return Ok(Step {
                reward: 0.0,
                terminated: false,
            });
        }
        // NEAT-AI makes an error of a reward below 0. Maps differ in size, so a tour counts
        // as a share of the one that the search started with.
        let plain = self.map.length(&self.map.always_the_nearest(0));
        Ok(Step {
            reward: -self.map.length(&self.best.0) / plain,
            terminated: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Whether `tour` gets to every one of so many cities once.
    fn is_whole(tour: &[usize], cities: usize) -> bool {
        let mut sorted = tour.to_vec();
        sorted.sort_unstable();
        sorted == Vec::from_iter(0..cities)
    }

    #[test]
    fn a_tour_stays_whole_whatever_the_answer() {
        for answer in [-1.0, 1.0] {
            let mut search = Search::new(Maps::Random(20), 500);
            search.frames = 50;
            search.with(3, |_| answer);
            assert_eq!(search.film.len(), 50);
            for (tour, length) in &search.film {
                assert!(is_whole(tour, 20), "{tour:?}");
                assert!((search.map.length(tour) - length).abs() < 1e-9);
            }
            // The shortest one counts, wherever it was on the way.
            let (best, length) = &search.best;
            assert!((search.map.length(best) - length).abs() < 1e-9);
            assert!(search.film.iter().all(|(_, other)| length <= other));
        }
    }

    #[test]
    fn a_shorter_tour_is_always_kept() {
        let mut search = Search::new(Maps::This(Map::burma()), 300);
        search.frames = 300;
        search.with(1, |_| -1.0);
        assert_eq!(search.film[0].0, Map::burma().always_the_nearest(0));
        assert!(search.film.is_sorted_by(|(_, one), (_, next)| one >= next));
        assert!(search.best.1 < search.film[0].1);

        // With a yes to everything, it gets longer too.
        search.with(1, |_| 1.0);
        assert!(!search.film.is_sorted_by(|(_, one), (_, next)| one >= next));
    }

    #[test]
    fn the_network_sees_what_a_swap_costs_and_what_is_left() {
        let mut search = Search::new(Maps::This(Map::burma()), 300);
        let mut seen = [0.0; INPUTS];
        search.reset(7, &mut seen).expect("a search");
        let mut left = 1.0;
        loop {
            let [costs, still] = seen;
            assert!((0.0..left).contains(&still), "{still} {left}");
            left = still;
            let before = search.length;
            let step = search.step(&[1.0], &mut seen).expect("a step");
            if step.terminated {
                break;
            }
            // Shorter ones can have come up after it.
            let longer = (search.length - before) / search.map.stride;
            assert!(longer <= f64::from(costs) + 1e-5, "{longer} {costs}");
        }
        assert!(left < 0.1, "it didn't try all of them: {left}");
    }

    #[test]
    fn a_seed_is_always_the_same_search() {
        let play = |seed| {
            let mut search = Search::new(Maps::Random(12), 200);
            let mut seen = [0.0; INPUTS];
            search.reset(seed, &mut seen).expect("a search");
            let reward = loop {
                let step = search.step(&[0.5 - seen[0]], &mut seen).expect("a step");
                if step.terminated {
                    break step.reward;
                }
                assert_eq!(step.reward, 0.0);
            };
            let plain = search.map.length(&search.map.always_the_nearest(0));
            assert!((reward + search.best.1 / plain).abs() < 1e-9, "{reward}");
            (search.best.0, reward)
        };
        assert_eq!(play(4), play(4));
        assert_ne!(play(4), play(5));
    }
}
