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

    /// TSPLIB's circuit board, which a machine drills 442 holes in. The distances are whole
    /// numbers.
    pub fn board() -> Self {
        let (holes, _) = BOARD.as_chunks::<2>();
        let places = holes.iter().map(|hole| hole.map(f64::from));
        Self::of(places.collect(), |[x, y], [to_x, to_y]| {
            (x - to_x).hypot(y - to_y).round()
        })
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

/// Where the holes are, as TSPLIB's `pcb442.tsp` has them: across, up, across, up, …
const BOARD: [u16; 884] = [
    200, 400, 200, 500, 200, 600, 200, 700, 200, 800, 200, 900, 200, 1000, 200, 1100, 200, 1200,
    200, 1300, 200, 1400, 200, 1500, 200, 1600, 200, 1700, 200, 1800, 200, 1900, 200, 2000, 200,
    2100, 200, 2200, 200, 2300, 200, 2400, 200, 2500, 200, 2600, 200, 2700, 200, 2800, 200, 2900,
    200, 3000, 200, 3100, 200, 3200, 200, 3300, 200, 3400, 200, 3500, 200, 3600, 300, 400, 300,
    500, 300, 600, 300, 700, 300, 800, 300, 900, 300, 1000, 300, 1100, 300, 1200, 300, 1300, 300,
    1400, 300, 1500, 300, 1600, 300, 1700, 300, 1800, 300, 1900, 300, 2000, 300, 2100, 300, 2200,
    300, 2300, 300, 2400, 300, 2500, 300, 2600, 300, 2700, 300, 2800, 300, 2900, 300, 3000, 300,
    3100, 300, 3200, 300, 3300, 300, 3400, 300, 3500, 400, 400, 400, 500, 400, 600, 400, 700, 400,
    800, 400, 900, 400, 1000, 400, 1100, 400, 1200, 400, 1300, 400, 1400, 400, 1500, 400, 1600,
    400, 1700, 400, 1800, 400, 1900, 400, 2000, 400, 2100, 400, 2200, 400, 2300, 400, 2400, 400,
    2500, 400, 2600, 400, 2700, 400, 2800, 400, 2900, 400, 3000, 400, 3100, 400, 3200, 400, 3300,
    400, 3400, 400, 3500, 400, 3600, 500, 1500, 500, 1829, 500, 3100, 600, 400, 700, 300, 700, 600,
    700, 1500, 700, 1600, 700, 1800, 700, 2100, 700, 2400, 700, 2700, 700, 3000, 700, 3300, 700,
    3600, 800, 300, 800, 600, 800, 1030, 800, 1500, 800, 1800, 800, 2100, 800, 2400, 800, 2600,
    800, 2700, 800, 3000, 800, 3300, 800, 3600, 900, 300, 900, 600, 900, 1500, 900, 1800, 900,
    2100, 900, 2400, 900, 2700, 900, 3000, 900, 3300, 900, 3600, 1000, 300, 1000, 600, 1000, 1100,
    1000, 1500, 1000, 1629, 1000, 1800, 1000, 2100, 1000, 2400, 1000, 2600, 1000, 2700, 1000, 3000,
    1000, 3300, 1000, 3600, 1100, 300, 1100, 600, 1100, 700, 1100, 900, 1100, 1500, 1100, 1800,
    1100, 2100, 1100, 2400, 1100, 2700, 1100, 3000, 1100, 3300, 1100, 3600, 1200, 300, 1200, 600,
    1200, 1500, 1200, 1700, 1200, 1800, 1200, 2100, 1200, 2400, 1200, 2700, 1200, 3000, 1200, 3300,
    1200, 3600, 1300, 300, 1300, 600, 1300, 700, 1300, 1130, 1300, 1500, 1300, 1800, 1300, 2100,
    1300, 2200, 1300, 2400, 1300, 2700, 1300, 3000, 1300, 3300, 1300, 3600, 1400, 300, 1400, 600,
    1400, 930, 1400, 1500, 1400, 1800, 1400, 2000, 1400, 2100, 1400, 2400, 1400, 2500, 1400, 2700,
    1400, 2820, 1400, 2900, 1400, 3000, 1400, 3300, 1400, 3600, 1500, 1500, 1500, 1800, 1500, 1900,
    1500, 2100, 1500, 2400, 1500, 2700, 1500, 2800, 1500, 2860, 1500, 3000, 1500, 3300, 1500, 3600,
    1600, 1100, 1600, 1300, 1600, 1500, 1600, 1800, 1600, 2100, 1600, 2400, 1600, 2700, 1600, 3000,
    1600, 3300, 1600, 3600, 1700, 1200, 1700, 1500, 1700, 1800, 1700, 2100, 1700, 2400, 1700, 3600,
    1800, 300, 1800, 600, 1800, 1230, 1800, 1500, 1800, 1800, 1800, 2100, 1800, 2400, 1900, 300,
    1900, 600, 1900, 3000, 1900, 3520, 2000, 300, 2000, 370, 2000, 600, 2000, 800, 2000, 900, 2000,
    1000, 2000, 1100, 2000, 1200, 2000, 1300, 2000, 1400, 2000, 1500, 2000, 1600, 2000, 1700, 2000,
    1800, 2000, 1900, 2000, 2000, 2000, 2100, 2000, 2200, 2000, 2300, 2000, 2400, 2000, 2500, 2000,
    2600, 2000, 2700, 2000, 2800, 2000, 2900, 2000, 3000, 2000, 3100, 2000, 3500, 2100, 300, 2100,
    600, 2100, 3200, 2200, 300, 2200, 469, 2200, 600, 2200, 3200, 2300, 300, 2300, 600, 2300, 3400,
    2400, 300, 2400, 600, 2400, 2100, 2500, 300, 2500, 800, 2600, 400, 2600, 500, 2600, 800, 2600,
    900, 2600, 1000, 2600, 1100, 2600, 1200, 2600, 1300, 2600, 1400, 2600, 1500, 2600, 1600, 2600,
    1700, 2600, 1800, 2600, 1900, 2600, 2000, 2600, 2100, 2600, 2200, 2600, 2300, 2600, 2400, 2600,
    2500, 2600, 2600, 2600, 2700, 2600, 2800, 2600, 2900, 2600, 3000, 2600, 3100, 2600, 3400, 2700,
    700, 2700, 800, 2700, 900, 2700, 1000, 2700, 1100, 2700, 1200, 2700, 1300, 2700, 1400, 2700,
    1500, 2700, 1600, 2700, 1700, 2700, 1800, 2700, 1900, 2700, 2000, 2700, 2100, 2700, 2200, 2700,
    2300, 2700, 2500, 2700, 2600, 2700, 2700, 2700, 2800, 2700, 2900, 2700, 3000, 2700, 3100, 2700,
    3200, 2700, 3300, 2700, 3400, 2700, 3500, 2700, 3600, 2700, 3700, 2700, 3800, 2800, 900, 2800,
    1130, 2900, 400, 2900, 500, 2900, 1400, 2900, 2400, 2900, 3000, 3000, 700, 3000, 800, 3000,
    900, 3000, 1000, 3000, 1100, 3000, 1200, 3000, 1300, 3000, 1500, 3000, 1600, 3000, 1700, 3000,
    1800, 3000, 1900, 3000, 2000, 3000, 2100, 3000, 2200, 3000, 2300, 3000, 2500, 3000, 2600, 3000,
    2700, 3000, 2800, 3000, 2900, 3000, 3000, 3000, 3100, 3000, 3200, 3000, 3300, 3000, 3400, 3000,
    3500, 3000, 3600, 3000, 3700, 3000, 3800, 150, 3500, 150, 3550, 469, 2550, 469, 3350, 469,
    3450, 540, 2330, 540, 2430, 620, 3650, 620, 3709, 750, 2550, 850, 520, 850, 700, 850, 2280,
    939, 740, 950, 2220, 910, 2600, 1050, 1050, 1150, 1350, 1170, 2280, 1220, 2210, 1350, 750,
    1350, 1700, 1350, 2140, 1450, 770, 1550, 300, 1550, 500, 1550, 1850, 1650, 1050, 1690, 2680,
    1710, 310, 1710, 510, 1750, 750, 1790, 2580, 1720, 2610, 1790, 3330, 1720, 3409, 1829, 2700,
    1829, 2800, 1829, 3450, 2060, 1650, 2050, 3150, 2170, 1900, 2110, 2000, 2120, 2750, 2150, 3250,
    2290, 1400, 2220, 2820, 2280, 3250, 2390, 1300, 2320, 1500, 2450, 710, 2620, 3650, 2750, 520,
    2760, 2360, 2850, 2200, 2850, 2700, 2850, 3350, 2930, 950, 2950, 1750, 2950, 2050, 520, 3200,
    2300, 3500, 2320, 3150, 530, 2100, 2550, 710, 750, 490, 0, 0,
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
        // The one that TSPLIB publishes to check a program with: from hole to hole, as they
        // are in the file.
        let board = Map::board();
        assert_eq!(board.length(&Vec::from_iter(0..442)), 221_440.0);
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
