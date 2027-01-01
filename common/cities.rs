//! Maps of cities, for the examples that look for a short tour through all of them.

use neat_ai::random::Numbers;

/// Cities, and how far it is from each one to each other.
///
/// A tour is the order in which it gets to them. It ends where it began.
#[derive(Debug, Clone)]
pub struct Map {
    /// Where the cities are: how far to the right, and how far up.
    pub places: Vec<[f64; 2]>,
    /// The distances from each city.
    distances: Vec<Vec<f64>>,
    /// About how far it is from a city to the next one of a tour: the more cities there
    /// are on a map, the closer they are.
    pub stride: f64,
}

impl Map {
    /// Cities anywhere on a flat square whose sides are 1 long. They follow from `seed`.
    pub fn random(seed: u32, cities: usize) -> Self {
        let numbers = Numbers::new(Some(seed));
        let places = (0..cities).map(|_| [numbers.next(), numbers.next()]);
        Self::of(places.collect(), |[x, y], [to_x, to_y]| {
            (x - to_x).hypot(y - to_y)
        })
    }

    /// The 14 cities in Burma of TSPLIB, a library of maps that people have compared their
    /// tours on since 1991.
    pub fn burma() -> Self {
        Self::on_the_globe(&BURMA)
    }

    /// TSPLIB's 22 places around the Mediterranean that Ulysses went to.
    pub fn ulysses() -> Self {
        Self::on_the_globe(&ULYSSES)
    }

    /// TSPLIB has degrees of latitude and longitude, whose digits after the point are
    /// minutes. The distance is the one that TSPLIB prescribes, in whole kilometres, so a
    /// length can be compared with the published ones.
    fn on_the_globe(places: &[[f64; 2]]) -> Self {
        let radians = |at: f64| {
            let degrees = at.trunc();
            (degrees + 5.0 * (at - degrees) / 3.0).to_radians()
        };
        let places = places.iter().map(|&[up, right]| [right, up]).collect();
        Self::of(places, |from, to| {
            let [[right, up], [to_right, to_up]] = [from, to].map(|place| place.map(radians));
            let (beside, above) = ((right - to_right).cos(), (up - to_up).cos());
            let both = (up + to_up).cos();
            let turn = 0.5 * ((1.0 + beside) * above - (1.0 - beside) * both);
            (6378.388 * turn.acos() + 1.0).trunc()
        })
    }

    fn of(places: Vec<[f64; 2]>, far: impl Fn([f64; 2], [f64; 2]) -> f64) -> Self {
        let distances = places.iter().enumerate().map(|(at, &from)| {
            let row = places.iter().enumerate();
            // It is 0 to itself, also where a formula rounds up.
            row.map(|(other, &to)| if at == other { 0.0 } else { far(from, to) })
                .collect()
        });
        let distances: Vec<Vec<f64>> = distances.collect();
        let cities = places.len() as f64;
        let mean = distances.iter().flatten().sum::<f64>() / (cities * (cities - 1.0));
        Self {
            stride: mean / cities.sqrt(),
            distances,
            places,
        }
    }

    /// How many cities there are.
    pub fn cities(&self) -> usize {
        self.places.len()
    }

    /// How far it is from one city to another.
    pub fn distance(&self, from: usize, to: usize) -> f64 {
        self.distances[from][to]
    }

    /// How long `tour` is, with the way back to where it began.
    pub fn length(&self, tour: &[usize]) -> f64 {
        let next = tour.iter().cycle().skip(1);
        tour.iter()
            .zip(next)
            .map(|(&from, &to)| self.distance(from, to))
            .sum()
    }

    /// The tour of who always goes to the nearest city that is left.
    pub fn always_the_nearest(&self, start: usize) -> Vec<usize> {
        let mut tour = vec![start];
        let mut left: Vec<_> = (0..self.cities()).filter(|&city| city != start).collect();
        let mut here = start;
        while !left.is_empty() {
            let far = |at: usize| self.distance(here, left[at]);
            let nearest = (0..left.len()).min_by(|&a, &b| far(a).total_cmp(&far(b)));
            here = left.remove(nearest.unwrap_or(0));
            tour.push(here);
        }
        tour
    }

    /// How long the shortest tour is. The work doubles with each city, so this is for small
    /// maps.
    ///
    /// It finds the shortest way from the last city through each set of the others to each
    /// of them, from the sets of one city to the set of all.
    pub fn shortest(&self) -> f64 {
        let others = self.cities() - 1;
        let sets = 1_usize << others;
        let mut ways = vec![f64::INFINITY; sets * others];
        for city in 0..others {
            ways[(1 << city) * others + city] = self.distance(others, city);
        }
        for set in 1..sets {
            for last in (0..others).filter(|last| set >> last & 1 == 1) {
                let way = ways[set * others + last];
                for to in (0..others).filter(|to| set >> to & 1 == 0) {
                    let longer = &mut ways[(set | 1 << to) * others + to];
                    *longer = longer.min(way + self.distance(last, to));
                }
            }
        }
        let all = ways[(sets - 1) * others..].iter().enumerate();
        all.map(|(last, way)| way + self.distance(last, others))
            .fold(f64::INFINITY, f64::min)
    }
}

/// Latitudes and longitudes, as TSPLIB's `burma14.tsp` has them.
const BURMA: [[f64; 2]; 14] = [
    [16.47, 96.10],
    [16.47, 94.44],
    [20.09, 92.54],
    [22.39, 93.37],
    [25.23, 97.24],
    [22.00, 96.05],
    [20.47, 97.02],
    [17.20, 96.29],
    [16.30, 97.38],
    [14.05, 98.12],
    [16.53, 97.38],
    [21.52, 95.59],
    [19.41, 97.13],
    [20.09, 94.55],
];

/// Latitudes and longitudes, as TSPLIB's `ulysses22.tsp` has them.
const ULYSSES: [[f64; 2]; 22] = [
    [38.24, 20.42],
    [39.57, 26.15],
    [40.56, 25.32],
    [36.26, 23.12],
    [33.48, 10.54],
    [37.56, 12.19],
    [38.42, 13.11],
    [37.52, 20.44],
    [41.23, 9.10],
    [41.17, 13.05],
    [36.08, -5.21],
    [38.47, 15.13],
    [38.15, 15.35],
    [37.51, 15.17],
    [35.49, 14.32],
    [39.36, 19.56],
    [38.09, 24.36],
    [36.09, 23.00],
    [40.44, 13.57],
    [40.33, 14.15],
    [40.37, 14.23],
    [37.57, 22.56],
];

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_length_is_the_published_one() {
        let burma = Map::burma();
        assert_eq!(burma.cities(), 14);
        assert_eq!(burma.shortest(), 3323.0);
        // The shortest tour through Ulysses' places that TSPLIB publishes.
        let tour = [
            1, 14, 13, 12, 7, 6, 15, 5, 11, 9, 10, 19, 20, 21, 16, 3, 2, 17, 22, 4, 18, 8,
        ];
        let ulysses = Map::ulysses();
        assert_eq!(ulysses.length(&tour.map(|city| city - 1)), 7013.0);
    }

    #[test]
    fn a_map_follows_from_its_seed() {
        let map = Map::random(1, 9);
        assert_eq!(map.places, Map::random(1, 9).places);
        assert_ne!(map.places, Map::random(2, 9).places);
        assert!(
            map.places
                .iter()
                .flatten()
                .all(|at| (0.0..1.0).contains(at))
        );
        for city in 0..9 {
            assert_eq!(map.distance(city, city), 0.0);
            assert_eq!(map.distance(city, 3), map.distance(3, city));
        }
    }

    #[test]
    fn the_nearest_city_is_next() {
        // Who goes to the nearest one from the middle has to come all the way back.
        let places = vec![[0.0, 0.0], [1.0, 0.0], [-1.5, 0.0], [3.0, 0.0]];
        let line = Map::of(places, |[a, _], [b, _]| (a - b).abs());
        let tour = line.always_the_nearest(0);
        assert_eq!(tour, [0, 1, 3, 2]);
        assert_eq!(line.length(&tour), 9.0);
        assert_eq!(line.shortest(), 9.0);
        assert_eq!(line.length(&[0, 3, 2, 1]), 11.0);
    }

    #[test]
    fn no_tour_is_shorter_than_the_shortest() {
        for seed in 0..20 {
            let map = Map::random(seed, 7);
            let shortest = map.shortest();
            let tours = (0..7).map(|start| map.length(&map.always_the_nearest(start)));
            assert!(tours.fold(f64::INFINITY, f64::min) >= shortest - 1e-12);
        }
    }
}
