//! The car in its valley, as a game that a network can play.

use neat_ai::episodes::{Environment, Fault, Step};
use neat_ai::random::Numbers;

/// An episode is over after this many steps.
pub const MOST_STEPS: u32 = 200;

/// Where the flag is.
pub const FLAG: f64 = 0.5;

/// The two ends of the road. At the left one is a wall.
pub const ROAD: [f64; 2] = [-1.2, 0.6];

/// How high the road is at `place`. The bottom of the valley is at about -0.52.
pub fn height(place: f64) -> f64 {
    0.55 + 0.45 * (3.0 * place).sin()
}

/// What the engine does.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Drive {
    Left,
    Coast,
    Right,
}

/// Where the car is, and how fast it drives.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Car {
    pub place: f64,
    pub speed: f64,
}

impl Car {
    /// Where the car is one step later.
    ///
    /// These are the equations of the well-known MountainCar benchmark. At its steepest
    /// the hill pulls two and a half times as strongly as the engine pushes.
    pub fn after(self, drive: Drive) -> Self {
        const ENGINE: f64 = 0.001;
        const GRAVITY: f64 = 0.0025;
        const FASTEST: f64 = 0.07;

        let push = match drive {
            Drive::Left => -ENGINE,
            Drive::Coast => 0.0,
            Drive::Right => ENGINE,
        };
        let speed = self.speed + push - GRAVITY * (3.0 * self.place).cos();
        let speed = speed.clamp(-FASTEST, FASTEST);
        let place = self.place + speed;
        let [wall, end] = ROAD;
        if place < wall {
            // It bumps into the wall.
            return Self {
                place: wall,
                speed: 0.0,
            };
        }
        Self {
            place: place.min(end),
            speed,
        }
    }
}

/// The game: reach the flag.
pub struct Climb {
    car: Car,
    steps: u32,
    /// Every state of the episode, for the picture.
    pub seen: Vec<Car>,
}

impl Climb {
    pub fn new() -> Self {
        Self {
            car: Car::default(),
            steps: 0,
            seen: Vec::new(),
        }
    }

    /// Writes what the network gets to see: the two numbers of the car.
    fn show(&mut self, observation: &mut [f32]) {
        let Car { place, speed } = self.car;
        observation.copy_from_slice(&[place as f32, speed as f32]);
        self.seen.push(self.car);
    }

    /// How high the car has been, on either side.
    fn highest(&self) -> f64 {
        let heights = self.seen.iter().map(|car| height(car.place));
        heights.fold(0.0, f64::max)
    }
}

/// What the engine does is the output with the highest number.
fn chosen(output: &[f32]) -> Drive {
    if output[0] > output[1] && output[0] > output[2] {
        Drive::Left
    } else if output[2] > output[1] {
        Drive::Right
    } else {
        Drive::Coast
    }
}

impl Environment for Climb {
    fn observation_len(&self) -> usize {
        2
    }

    fn max_steps(&self) -> u32 {
        MOST_STEPS
    }

    /// The car starts at rest, somewhere near the bottom of the valley.
    fn reset(&mut self, seed: u32, observation: &mut [f32]) -> Result<(), Fault> {
        self.car = Car {
            place: -0.6 + 0.2 * Numbers::new(Some(seed)).next(),
            speed: 0.0,
        };
        self.steps = 0;
        self.seen.clear();
        self.show(observation);
        Ok(())
    }

    fn step(&mut self, output: &[f32], observation: &mut [f32]) -> Result<Step, Fault> {
        self.car = self.car.after(chosen(output));
        self.steps += 1;
        self.show(observation);
        // NEAT-AI makes an error of a reward below 0. So nothing is given for the flag,
        // and what is taken for not reaching it is how much higher the flag is than the
        // car ever was.
        let terminated = self.car.place >= FLAG;
        let reward = if self.steps == MOST_STEPS && !terminated {
            self.highest() - height(FLAG)
        } else {
            0.0
        };
        Ok(Step { reward, terminated })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const EVERY: [Drive; 3] = [Drive::Left, Drive::Coast, Drive::Right];

    #[test]
    fn a_step_is_the_one_of_the_benchmark() {
        let car = Car {
            place: -0.5,
            speed: 0.0,
        };
        // 0.0025 × cos(-1.5) is 0.000176843.
        for (drive, speed) in EVERY
            .into_iter()
            .zip([-0.001176843, -0.000176843, 0.000823157])
        {
            let after = car.after(drive);
            assert!((after.speed - speed).abs() < 1e-9, "{after:?}");
            assert!((after.place + 0.5 - speed).abs() < 1e-9, "{after:?}");
        }
    }

    #[test]
    fn the_car_stays_on_the_road_and_has_a_highest_speed() {
        for (place, drive) in [(-1.2, Drive::Left), (0.6, Drive::Right)] {
            for speed in [-0.07, 0.07] {
                let after = Car { place, speed }.after(drive);
                assert!((ROAD[0]..=ROAD[1]).contains(&after.place), "{after:?}");
                assert!(after.speed.abs() <= 0.07, "{after:?}");
            }
        }
        let bump = Car {
            place: -1.19,
            speed: -0.05,
        };
        let wall = Car {
            place: -1.2,
            speed: 0.0,
        };
        assert_eq!(bump.after(Drive::Left), wall);
    }

    #[test]
    fn the_highest_number_drives() {
        let cases = [[3.0, 1.0, 2.0], [1.0, 3.0, 2.0], [1.0, 2.0, 3.0]];
        assert_eq!(cases.map(|output| chosen(&output)), EVERY);
    }

    /// Plays an episode, with `drive` at the wheel. Gives the sum of the rewards too.
    fn episode(seed: u32, drive: impl Fn(&[f32]) -> Drive) -> (Climb, f64) {
        let (mut game, mut seen, mut total) = (Climb::new(), [0.0; 2], 0.0);
        game.reset(seed, &mut seen).expect("it starts");
        for _ in 0..game.max_steps() {
            let output = EVERY.map(|one| f32::from(u8::from(one == drive(&seen))));
            let step = game.step(&output, &mut seen).expect("a step");
            total += step.reward;
            assert_eq!(seen, [game.car.place as f32, game.car.speed as f32]);
            if step.terminated {
                break;
            }
        }
        (game, total)
    }

    #[test]
    fn an_episode_follows_from_its_seed() {
        let first = |seed| episode(seed, |_| Drive::Coast).0.seen[0];
        assert_eq!(first(1), first(1));
        assert_ne!(first(1), first(2));
        for seed in 0..100 {
            let Car { place, speed } = first(seed);
            assert!((-0.6..=-0.4).contains(&place) && speed == 0.0, "{place}");
        }
    }

    #[test]
    fn full_speed_ahead_does_not_reach_the_flag() {
        for seed in 0..100 {
            let (game, total) = episode(seed, |_| Drive::Right);
            assert_eq!(game.seen.len(), 201);
            assert_eq!(total, game.highest() - height(FLAG));
            assert!(total < -0.5, "{total}");
        }
    }

    #[test]
    fn swinging_does() {
        for seed in 0..100 {
            // Push the way that the car rolls.
            let (game, total) = episode(seed, |seen| match seen[1] > 0.0 {
                true => Drive::Right,
                false => Drive::Left,
            });
            assert!(game.car.place >= FLAG && game.seen.len() < 200, "{seed}");
            assert_eq!(total, 0.0);
        }
    }
}
