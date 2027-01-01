//! The cart with the pole, as a game that a network can play.

use neat_ai::episodes::{Environment, Fault, Step};
use neat_ai::random::Numbers;

/// An episode is over after this many steps, which is ten seconds.
pub const MOST_STEPS: u32 = 500;

/// How strongly the network pushes, and how strongly the wind does, in newtons.
const PUSH: f64 = 10.0;
const WIND: f64 = 18.0;

/// How often there is a gust of wind: in three steps of ten.
const GUSTS: f64 = 0.3;

/// Where the cart and the pole are, and how fast they move.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Cart {
    /// How far the cart is from the middle of the track, in metres.
    pub place: f64,
    /// How fast it moves, in metres per second.
    pub speed: f64,
    /// How far the pole leans, in radians. Right is above 0.
    pub lean: f64,
    /// How fast it falls, in radians per second.
    pub fall: f64,
}

impl Cart {
    /// Where everything is 0.02 seconds later, with a `force` on the cart in newtons.
    ///
    /// These are the equations of the well-known CartPole benchmark: a cart of 1 kg
    /// without friction, and a pole of 1 m and 0.1 kg.
    pub fn after(self, force: f64) -> Self {
        const SECONDS: f64 = 0.02;
        const GRAVITY: f64 = 9.8;
        const POLE: f64 = 0.1;
        const BOTH: f64 = 1.0 + POLE;
        /// Half the length of the pole.
        const HALF: f64 = 0.5;

        let (sin, cos) = self.lean.sin_cos();
        let pushed = (force + POLE * HALF * self.fall.powi(2) * sin) / BOTH;
        let falls = (GRAVITY * sin - cos * pushed) / (HALF * (4.0 / 3.0 - POLE * cos * cos / BOTH));
        let moves = pushed - POLE * HALF * falls * cos / BOTH;

        let speed = self.speed + SECONDS * moves;
        let fall = self.fall + SECONDS * falls;
        Self {
            place: self.place + SECONDS * speed,
            speed,
            lean: self.lean + SECONDS * fall,
            fall,
        }
    }

    /// Whether the pole leans more than 12 degrees, or the cart has left the track.
    pub fn is_lost(self) -> bool {
        self.lean.abs() > 12_f64.to_radians() || self.place.abs() > 2.4
    }
}

/// The game: keep the pole up, in a wind that pushes the cart at random.
pub struct Balance {
    cart: Cart,
    steps: u32,
    /// What the start and the wind follow from.
    random: Numbers,
    /// Every state of the episode, for the picture.
    pub seen: Vec<Cart>,
}

impl Balance {
    pub fn new() -> Self {
        Self {
            cart: Cart::default(),
            steps: 0,
            random: Numbers::new(Some(0)),
            seen: Vec::new(),
        }
    }

    /// Writes what the network gets to see: the four numbers of the cart.
    fn show(&mut self, observation: &mut [f32]) {
        let Cart {
            place,
            speed,
            lean,
            fall,
        } = self.cart;
        observation.copy_from_slice(&[place, speed, lean, fall].map(|number| number as f32));
        self.seen.push(self.cart);
    }
}

impl Environment for Balance {
    fn observation_len(&self) -> usize {
        4
    }

    fn max_steps(&self) -> u32 {
        MOST_STEPS
    }

    /// An episode starts a little off balance.
    fn reset(&mut self, seed: u32, observation: &mut [f32]) -> Result<(), Fault> {
        self.random = Numbers::new(Some(seed));
        let little = || self.random.next() * 0.2 - 0.1;
        self.cart = Cart {
            place: little(),
            speed: little(),
            lean: little(),
            fall: little(),
        };
        self.steps = 0;
        self.seen.clear();
        self.show(observation);
        Ok(())
    }

    /// The network has one output. Above 0 it pushes the cart to the right, and
    /// otherwise to the left.
    fn step(&mut self, output: &[f32], observation: &mut [f32]) -> Result<Step, Fault> {
        let mut force = if output[0] > 0.0 { PUSH } else { -PUSH };
        if self.random.next() < GUSTS {
            force += if self.random.next() < 0.5 {
                -WIND
            } else {
                WIND
            };
        }
        self.cart = self.cart.after(force);
        self.steps += 1;
        self.show(observation);
        // NEAT-AI makes an error of a reward below 0. So nothing is given for balancing,
        // and what is taken for losing is the share of the steps that were left.
        let terminated = self.cart.is_lost();
        let left = f64::from(MOST_STEPS - self.steps) / f64::from(MOST_STEPS);
        let reward = if terminated { -left } else { 0.0 };
        Ok(Step { reward, terminated })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A cart that stands still, with a pole that leans.
    fn leaning(lean: f64) -> Cart {
        Cart {
            lean,
            ..Cart::default()
        }
    }

    #[test]
    fn a_push_moves_the_cart_and_tips_the_pole_the_other_way() {
        assert_eq!(Cart::default().after(0.0), Cart::default());
        for force in [PUSH, -PUSH] {
            let cart = Cart::default().after(force);
            assert!(cart.speed * force > 0.0 && cart.place * force > 0.0);
            assert!(cart.fall * force < 0.0 && cart.lean * force < 0.0);
        }
    }

    #[test]
    fn a_pole_that_leans_falls() {
        let mut cart = leaning(0.05);
        let steps = (0..MOST_STEPS).take_while(|_| {
            cart = cart.after(0.0);
            !cart.is_lost()
        });
        assert!((10..100).contains(&steps.count()));
        assert!(cart.lean > 0.05);
    }

    #[test]
    fn the_limits_are_12_degrees_and_the_ends_of_the_track() {
        let at = |place| Cart {
            place,
            ..Cart::default()
        };
        assert!(!leaning(0.2).is_lost() && !at(2.3).is_lost());
        for cart in [leaning(0.21), leaning(-0.21), at(2.5), at(-2.5)] {
            assert!(cart.is_lost(), "{cart:?}");
        }
    }

    /// Plays an episode, pushing to the right wherever `right` says so. Gives the sum of
    /// the rewards too. What the network gets to see is always where the cart is.
    fn episode(seed: u32, right: impl Fn(&[f32]) -> bool) -> (Balance, f64) {
        let (mut game, mut seen, mut total) = (Balance::new(), [0.0; 4], 0.0);
        game.reset(seed, &mut seen).expect("it starts");
        for _ in 0..game.max_steps() {
            let output = if right(&seen) { 1.0 } else { -1.0 };
            let step = game.step(&[output], &mut seen).expect("a step");
            total += step.reward;
            let Cart {
                place,
                speed,
                lean,
                fall,
            } = game.cart;
            assert_eq!(seen, [place, speed, lean, fall].map(|number| number as f32));
            if step.terminated {
                break;
            }
        }
        (game, total)
    }

    #[test]
    fn an_episode_follows_from_its_seed() {
        let always = |_: &[f32]| true;
        let (one, same, other) = (episode(1, always), episode(1, always), episode(2, always));
        assert_eq!(one.0.seen, same.0.seen);
        assert_ne!(one.0.seen, other.0.seen);
        for seed in 0..100 {
            let Cart {
                place,
                speed,
                lean,
                fall,
            } = episode(seed, always).0.seen[0];
            let start = [place, speed, lean, fall];
            assert!(start.iter().all(|number| number.abs() <= 0.1), "{start:?}");
        }
    }

    #[test]
    fn a_gust_comes_in_three_steps_of_ten_from_either_side() {
        let (mut left, mut right, mut all) = (0, 0, 0);
        for seed in 0..200 {
            let game = episode(seed, |_| true).0;
            for step in game.seen.windows(2) {
                let after = |force| step[0].after(force) == step[1];
                let (gust_left, gust_right) = (after(PUSH - WIND), after(PUSH + WIND));
                assert!(gust_left || gust_right || after(PUSH), "{step:?}");
                left += u32::from(gust_left);
                right += u32::from(gust_right);
                all += 1;
            }
        }
        for gusts in [left, right] {
            let share = f64::from(gusts) / f64::from(all);
            assert!((0.12..0.18).contains(&share), "{share}");
        }
    }

    #[test]
    fn losing_costs_the_steps_that_were_left() {
        // Always to the right: the pole soon falls to the left.
        let (game, total) = episode(1, |_| true);
        let steps = game.seen.len() - 1;
        assert!(game.cart.is_lost() && steps < 50, "{steps}");
        assert!(
            (total + 1.0 - steps as f64 / 500.0).abs() < 1e-12,
            "{total}"
        );
    }

    #[test]
    fn a_simple_rule_does_better_than_none() {
        let mean = |right: fn(&[f32]) -> bool| {
            let steps = (0..100).map(|seed| episode(seed, right).0.seen.len() - 1);
            steps.sum::<usize>() / 100
        };
        // To the side that the pole leans or falls to.
        let rule = mean(|seen| seen[2] + seen[3] > 0.0);
        let none = mean(|_| true);
        assert!(rule > 5 * none, "{rule} {none}");
    }
}
