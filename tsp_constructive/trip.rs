//! Planning a tour through all the cities of a map, as a game that a network can play.

use neat_ai::episodes::{Environment, Fault, Step};
use neat_ai_examples::cities::Map;

/// The network sees so much of a city that could be the next one.
pub const INPUTS: usize = 3;

/// Which map is in an episode.
#[derive(Debug, Clone)]
pub enum Maps {
    /// A random one that follows from the seed, with 10 to 16 cities.
    Small,
    /// A random one that follows from the seed, with so many cities.
    Random(usize),
    /// This one. The seed is the city to start from.
    This(Map),
}

/// A tour that grows by one city at a time.
///
/// Each step shows the network one of the cities that are left, and it answers with one
/// number. When it has seen all of them, the one with the highest number is next. So the
/// same network works for any number of cities.
pub struct Trip {
    maps: Maps,
    pub map: Map,
    pub tour: Vec<usize>,
    /// The cities that the tour has not been to.
    left: Vec<usize>,
    /// Which one of them the network looks at.
    at: usize,
    /// The best answer so far, and which one of the cities it is about.
    best: (f32, usize),
}

impl Trip {
    pub fn new(maps: Maps) -> Self {
        Self {
            maps,
            map: Map::random(0, 3),
            tour: Vec::new(),
            left: Vec::new(),
            at: 0,
            best: (f32::NEG_INFINITY, 0),
        }
    }

    /// Writes what the network gets to see of a city: how far it is from here, from where
    /// the tour began, and from the other cities that are left, on average.
    fn show(&self, observation: &mut [f32]) {
        let city = self.left[self.at];
        let here = self.tour[self.tour.len() - 1];
        let others: f64 = self
            .left
            .iter()
            .map(|&other| self.map.distance(city, other))
            .sum();
        let others = others / (self.left.len() - 1).max(1) as f64;
        let distances = [
            self.map.distance(here, city),
            self.map.distance(city, self.tour[0]),
            others,
        ];
        // In strides, so that a map in kilometres looks like any other.
        let stride = self.map.stride;
        observation.copy_from_slice(&distances.map(|far| (far / stride) as f32));
    }
}

impl Environment for Trip {
    fn observation_len(&self) -> usize {
        INPUTS
    }

    /// The episode ends by itself when the tour is complete.
    fn max_steps(&self) -> u32 {
        u32::MAX
    }

    fn reset(&mut self, seed: u32, observation: &mut [f32]) -> Result<(), Fault> {
        let start;
        (self.map, start) = match &self.maps {
            Maps::Small => (Map::random(seed, 10 + seed as usize % 7), 0),
            Maps::Random(cities) => (Map::random(seed, *cities), 0),
            Maps::This(map) => (map.clone(), seed as usize % map.cities()),
        };
        self.tour = vec![start];
        self.left = (0..self.map.cities())
            .filter(|&city| city != start)
            .collect();
        self.at = 0;
        self.best = (f32::NEG_INFINITY, 0);
        self.show(observation);
        Ok(())
    }

    fn step(&mut self, output: &[f32], observation: &mut [f32]) -> Result<Step, Fault> {
        if output[0] > self.best.0 {
            self.best = (output[0], self.at);
        }
        self.at += 1;
        if self.at == self.left.len() {
            self.tour.push(self.left.remove(self.best.1));
            self.at = 0;
            self.best = (f32::NEG_INFINITY, 0);
        }
        if !self.left.is_empty() {
            self.show(observation);
            return Ok(Step {
                reward: 0.0,
                terminated: false,
            });
        }
        // NEAT-AI makes an error of a reward below 0. Maps differ in size, so a tour counts
        // as a share of the one that always goes to the nearest city.
        let plain = self.map.always_the_nearest(self.tour[0]);
        Ok(Step {
            reward: -self.map.length(&self.tour) / self.map.length(&plain),
            terminated: true,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The tour of someone who answers with `answer`, and its reward.
    fn tour(maps: Maps, seed: u32, answer: impl Fn([f32; INPUTS]) -> f32) -> (Trip, f64) {
        let mut trip = Trip::new(maps);
        let mut seen = [0.0; INPUTS];
        trip.reset(seed, &mut seen).expect("a map");
        loop {
            let step = trip.step(&[answer(seen)], &mut seen).expect("a step");
            if step.terminated {
                return (trip, step.reward);
            }
            assert_eq!(step.reward, 0.0);
        }
    }

    #[test]
    fn the_highest_answer_is_the_next_city() {
        let (trip, reward) = tour(Maps::Random(12), 5, |[here, ..]| -here);
        assert_eq!(trip.tour, trip.map.always_the_nearest(0));
        assert_eq!(reward, -1.0);
        let (trip, reward) = tour(Maps::Random(12), 5, |[here, ..]| here);
        assert!(reward < -1.0);
        let mut all = trip.tour;
        all.sort_unstable();
        assert!(all.into_iter().eq(0..12));
    }

    #[test]
    fn the_network_sees_how_far_a_city_is() {
        let mut trip = Trip::new(Maps::Small);
        trip.map = Map::random(4, 6);
        // It began in city 5, is in city 2, and looks at city 0.
        trip.tour = vec![5, 2];
        trip.left = vec![1, 0, 3];
        trip.at = 1;
        let mut seen = [0.0; INPUTS];
        trip.show(&mut seen);
        let far = |to| trip.map.distance(0, to) / trip.map.stride;
        for (seen, far) in seen.iter().zip([far(2), far(5), (far(1) + far(3)) / 2.0]) {
            assert!((f64::from(*seen) - far).abs() < 1e-6, "{seen} {far}");
        }
    }

    #[test]
    fn a_map_in_kilometres_looks_like_any_other() {
        for maps in [
            Maps::This(Map::burma()),
            Maps::This(Map::ulysses()),
            Maps::Random(100),
        ] {
            let mut seen = [0.0; INPUTS];
            Trip::new(maps).reset(0, &mut seen).expect("a map");
            assert!(
                seen.iter().all(|far| (0.01..20.0).contains(far)),
                "{seen:?}"
            );
        }
    }

    #[test]
    fn a_seed_is_a_map_or_a_start() {
        let first = |maps, seed| tour(maps, seed, |[here, ..]| -here).0;
        for seed in 0..7 {
            assert_eq!(first(Maps::Small, seed).tour.len(), 10 + seed as usize);
        }
        let places = |seed| first(Maps::Small, seed).map.places;
        assert_eq!(places(3), places(3));
        assert_ne!(places(3), places(10));
        assert_eq!(first(Maps::This(Map::burma()), 15).tour[0], 1);
    }

    #[test]
    fn the_last_city_has_no_others() {
        let mut trip = Trip::new(Maps::Small);
        trip.map = Map::random(1, 3);
        trip.tour = vec![0, 1];
        trip.left = vec![2];
        let mut seen = [9.0; INPUTS];
        trip.show(&mut seen);
        assert_eq!(seen[2], 0.0);
        assert!(seen[0] > 0.0 && seen[1] > 0.0);
    }
}
