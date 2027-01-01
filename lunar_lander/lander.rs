//! The lander above the moon, as a game that a network can play.

use std::f64::consts::PI;

use neat_ai::episodes::{Environment, Fault, Step};
use neat_ai::random::Numbers;

/// A flight is over after this many steps of a tenth of a second.
pub const MOST_STEPS: u32 = 600;

/// The pad reaches so far to the left and to the right of its middle, in metres.
pub const PAD: f64 = 8.0;

/// The lander may fly so far to the left and to the right, in metres.
pub const WORLD: f64 = 50.0;

/// Nothing is pulled down as gently as on the moon, in metres per second, each second.
const GRAVITY: f64 = 1.62;

/// The speed that the lander's legs can take, in metres per second.
const GENTLE: f64 = 2.0;

/// So far may the lander lean when it touches the ground, in radians. It is 11 degrees.
const UPRIGHT: f64 = 0.2;

/// Which way a small engine turns the lander.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub enum Turn {
    Left,
    #[default]
    Not,
    Right,
}

/// What the engines do.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Burn {
    /// Whether the big engine at the bottom burns. It pushes the lander to where its top
    /// points.
    pub main: bool,
    pub turn: Turn,
}

impl Burn {
    /// What the two outputs of a network mean.
    fn of(output: &[f32]) -> Self {
        Self {
            main: output[0] >= 0.5,
            turn: if output[1] >= 0.5 {
                Turn::Left
            } else if output[1] <= -0.5 {
                Turn::Right
            } else {
                Turn::Not
            },
        }
    }
}

/// Where the lander is and how it moves, in metres, seconds and radians.
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct Lander {
    pub x: f64,
    pub height: f64,
    /// The speed to the right.
    pub across: f64,
    /// The speed upwards. It is below 0 when the lander falls.
    pub up: f64,
    /// How far the lander leans to the left.
    pub lean: f64,
    /// How fast it turns to the left.
    pub spin: f64,
}

/// How a flight can end.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum End {
    Landed,
    Crashed,
    /// It left the picture on one side.
    Lost,
    /// It was still flying after the last step.
    Flying,
}

impl Lander {
    /// Where the lander is one step later.
    pub fn after(self, burn: Burn) -> Self {
        const STEP: f64 = 0.1;
        /// The big engine is three times as strong as what pulls the lander down.
        const ENGINE: f64 = 5.0;
        const TURN: f64 = 1.5;

        let push = if burn.main { ENGINE } else { 0.0 };
        let turn = match burn.turn {
            Turn::Left => TURN,
            Turn::Not => 0.0,
            Turn::Right => -TURN,
        };
        let across = self.across - self.lean.sin() * push * STEP;
        let up = self.up + (self.lean.cos() * push - GRAVITY) * STEP;
        let spin = self.spin + turn * STEP;
        Self {
            x: self.x + across * STEP,
            height: self.height + up * STEP,
            across,
            up,
            lean: self.lean + spin * STEP,
            spin,
        }
    }

    /// How the flight to the pad at `pad` ended, or `Flying`.
    pub fn end(&self, pad: f64) -> End {
        if self.x.abs() > WORLD {
            End::Lost
        } else if self.height > 0.0 {
            End::Flying
        } else if (self.x - pad).abs() <= PAD
            && self.lean.abs() <= UPRIGHT
            && self.up.abs() <= GENTLE
            && self.across.abs() <= GENTLE
        {
            End::Landed
        } else {
            End::Crashed
        }
    }

    /// How bad it is that the flight is over, from 0 for a landing to 1.
    fn harm(&self, pad: f64) -> f64 {
        match self.end(pad) {
            End::Landed => return 0.0,
            End::Lost => return 1.0,
            End::Crashed | End::Flying => {}
        }
        // Who is still flying falls from there, without any engine.
        let fall = (self.up.powi(2) + 2.0 * GRAVITY * self.height.max(0.0)).sqrt();
        let over = |value: f64, allowed: f64, worst: f64| {
            ((value.abs() - allowed) / worst).clamp(0.0, 1.0)
        };
        let beside = over(self.x - pad, PAD, WORLD);
        let fast = over(fall.hypot(self.across), GENTLE, 20.0);
        let leaning = over(self.lean, UPRIGHT, PI);
        // Every landing is better than the best crash.
        0.1 + 0.3 * (beside + fast + leaning)
    }
}

/// The game: land on the pad.
pub struct Descent {
    lander: Lander,
    steps: u32,
    /// Where the middle of the pad is.
    pub pad: f64,
    /// Every state of the flight and what the engines did before it, for the picture.
    pub seen: Vec<(Lander, Burn)>,
}

impl Descent {
    pub fn new() -> Self {
        Self {
            lander: Lander::default(),
            steps: 0,
            pad: 0.0,
            seen: Vec::new(),
        }
    }

    /// How the flight ended.
    pub fn end(&self) -> End {
        self.lander.end(self.pad)
    }

    /// Writes what the network gets to see. Each number is about 1 where it starts to
    /// matter.
    fn show(&self, observation: &mut [f32]) {
        let at = &self.lander;
        observation.copy_from_slice(&[
            ((at.x - self.pad) / 25.0) as f32,
            (at.height / 50.0) as f32,
            (at.across / 5.0) as f32,
            (at.up / 5.0) as f32,
            (at.lean / 0.5) as f32,
            at.spin as f32,
        ]);
    }
}

impl Environment for Descent {
    fn observation_len(&self) -> usize {
        6
    }

    fn max_steps(&self) -> u32 {
        MOST_STEPS
    }

    /// The lander is high up on the left, already moving and a little crooked. The pad is
    /// somewhere in the middle.
    fn reset(&mut self, seed: u32, observation: &mut [f32]) -> Result<(), Fault> {
        let numbers = Numbers::new(Some(seed));
        let about = |middle: f64, most: f64| middle + (2.0 * numbers.next() - 1.0) * most;
        self.lander = Lander {
            x: about(-20.0, 25.0),
            height: about(80.0, 20.0),
            across: about(2.0, 3.0),
            up: about(0.0, 2.0),
            lean: about(0.0, 0.25),
            spin: 0.0,
        };
        self.pad = about(0.0, 20.0);
        self.steps = 0;
        self.seen.clear();
        self.seen.push((self.lander, Burn::default()));
        self.show(observation);
        Ok(())
    }

    fn step(&mut self, output: &[f32], observation: &mut [f32]) -> Result<Step, Fault> {
        let burn = Burn::of(output);
        self.lander = self.lander.after(burn);
        self.steps += 1;
        self.seen.push((self.lander, burn));
        self.show(observation);
        // NEAT-AI makes an error of a reward below 0. So nothing is given for a landing,
        // and everything else costs something.
        let terminated = self.end() != End::Flying;
        let reward = if terminated || self.steps == MOST_STEPS {
            -self.lander.harm(self.pad)
        } else {
            0.0
        };
        Ok(Step { reward, terminated })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const UP: Lander = Lander {
        x: 0.0,
        height: 10.0,
        across: 0.0,
        up: 0.0,
        lean: 0.0,
        spin: 0.0,
    };
    const DOWN: Lander = Lander {
        height: -0.1,
        up: -1.0,
        ..UP
    };
    const MAIN: Burn = Burn {
        main: true,
        turn: Turn::Not,
    };

    #[test]
    fn it_falls_unless_the_big_engine_burns() {
        let falls = UP.after(Burn::default());
        assert!((falls.up + 0.162).abs() < 1e-12 && falls.height < UP.height);
        let rises = UP.after(MAIN);
        assert!((rises.up - 0.338).abs() < 1e-12 && rises.height > UP.height);
        assert_eq!(rises.across, 0.0);
    }

    #[test]
    fn who_leans_is_pushed_to_that_side() {
        let left = Lander { lean: 0.5, ..UP }.after(MAIN);
        assert!(left.across < 0.0 && left.x < 0.0);
        let right = Lander { lean: -0.5, ..UP }.after(MAIN);
        assert_eq!(right.across, -left.across);
        assert!(left.up < UP.after(MAIN).up);
    }

    #[test]
    fn a_turn_goes_on_until_the_other_engine_stops_it() {
        let turn = |turn| Burn { main: false, turn };
        let once = UP.after(turn(Turn::Left));
        assert!(once.spin > 0.0 && once.lean > 0.0);
        let on = once.after(turn(Turn::Not));
        assert!(on.spin == once.spin && on.lean > once.lean);
        assert_eq!(on.after(turn(Turn::Right)).spin, 0.0);
    }

    #[test]
    fn two_outputs_say_what_the_engines_do() {
        let burn = |main, turn| Burn { main, turn };
        assert_eq!(Burn::of(&[0.5, 0.5]), burn(true, Turn::Left));
        assert_eq!(Burn::of(&[0.4, -0.5]), burn(false, Turn::Right));
        assert_eq!(Burn::of(&[-1.0, 0.4]), burn(false, Turn::Not));
    }

    #[test]
    fn a_landing_is_gentle_upright_and_on_the_pad() {
        assert_eq!(DOWN.end(0.0), End::Landed);
        assert_eq!(DOWN.end(PAD), End::Landed);
        assert_eq!(UP.end(0.0), End::Flying);
        let at = |x| Lander { x, ..DOWN };
        assert_eq!(at(WORLD + 1.0).end(WORLD), End::Lost);
        assert_eq!(at(0.0).end(PAD + 1.0), End::Crashed);
        for crashed in [
            Lander { up: -2.1, ..DOWN },
            Lander {
                across: 2.1,
                ..DOWN
            },
            Lander { lean: 0.3, ..DOWN },
            Lander { lean: -0.3, ..DOWN },
        ] {
            assert_eq!(crashed.end(0.0), End::Crashed, "{crashed:?}");
        }
    }

    #[test]
    fn a_better_crash_does_less_harm() {
        let crash = |x, up| Lander { x, up, ..DOWN }.harm(0.0);
        assert_eq!(crash(0.0, -1.0), 0.0);
        assert!(crash(9.0, -1.0) >= 0.1);
        assert!(crash(20.0, -1.0) > crash(9.0, -1.0));
        assert!(crash(20.0, -9.0) > crash(20.0, -1.0));
        assert_eq!(crash(WORLD + 1.0, -1.0), 1.0);
        // Hanging in the air is no way out.
        assert!(UP.harm(0.0) > crash(0.0, -3.0), "{}", UP.harm(0.0));
    }

    #[test]
    fn a_network_sees_the_pad_from_where_it_is() {
        let mut game = Descent::new();
        game.pad = 10.0;
        game.lander = Lander {
            x: 35.0,
            height: 50.0,
            across: -5.0,
            up: 10.0,
            lean: -0.5,
            spin: 2.0,
        };
        let mut seen = [0.0; 6];
        game.show(&mut seen);
        assert_eq!(seen, [1.0, 1.0, -1.0, 2.0, -1.0, 2.0]);
        for seed in 0..200 {
            game.reset(seed, &mut seen).expect("a flight");
            assert!(seen.iter().all(|value| value.abs() < 3.0), "{seen:?}");
            assert!(game.pad.abs() <= 20.0 && game.end() == End::Flying);
        }
    }

    #[test]
    fn a_seed_is_always_the_same_flight() {
        let mut game = Descent::new();
        let mut flight = |seed| {
            let mut observation = [0.0; 6];
            game.reset(seed, &mut observation).expect("a flight");
            let fall = loop {
                let step = game.step(&[0.0, 0.0], &mut observation).expect("a step");
                if step.terminated {
                    break step;
                }
                assert_eq!(step.reward, 0.0);
            };
            assert!(fall.reward < -0.1);
            (game.pad, game.seen.clone())
        };
        let first = flight(1);
        assert_eq!(first, flight(1));
        assert_ne!(first.0, flight(2).0);
    }
}
