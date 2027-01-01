//! Mazes, and a game in which a network walks through them.

use neat_ai::episodes::{Environment, Fault, Step};
use neat_ai::random::Numbers;
use neat_ai_examples::grid::{Cell, along, back, left, next, right};

/// A maze has this many cells on each side. The ones on the edge are walls.
pub const SIDE: i32 = 13;

/// An episode is over after this many steps. Going everywhere takes 140.
pub const MOST_STEPS: u32 = 200;

/// Where every walk starts, and where it should end.
pub const START: Cell = [1, 1];
pub const GOAL: Cell = [SIDE - 2, SIDE - 2];

const WAYS: [Cell; 4] = [[0, -1], [1, 0], [0, 1], [-1, 0]];

/// A maze without loops: there is one way from each cell to each other.
#[derive(Debug, Clone, PartialEq)]
pub struct Maze {
    /// For each cell how many steps it is to the goal. A wall has none.
    steps: Vec<Option<u32>>,
}

impl Maze {
    /// The maze that follows from `seed`.
    pub fn new(seed: u32) -> Self {
        let chance = Numbers::new(Some(seed));
        let mut maze = Self {
            steps: vec![None; (SIDE * SIDE) as usize],
        };
        // Dig from room to room, where every second cell is one. Where all rooms around
        // are dug already, go back to the last one that has another neighbour.
        let mut way_back = vec![START];
        maze.dig(START);
        while let Some(&room) = way_back.last() {
            let around = WAYS.map(|way| (next(room, way), next(next(room, way), way)));
            let new = around.into_iter().filter(|&(_, room)| {
                room.iter().all(|at| (0..SIDE).contains(at)) && !maze.is_open(room)
            });
            let new: Vec<_> = new.collect();
            if new.is_empty() {
                way_back.pop();
                continue;
            }
            let (door, room) = new[(chance.next() * new.len() as f64) as usize];
            maze.dig(door);
            maze.dig(room);
            way_back.push(room);
        }
        maze.count_steps();
        maze
    }

    fn at(cell: Cell) -> usize {
        (cell[1] * SIDE + cell[0]) as usize
    }

    fn dig(&mut self, cell: Cell) {
        self.steps[Self::at(cell)] = Some(u32::MAX);
    }

    /// Goes from the goal to every open cell.
    fn count_steps(&mut self) {
        let mut here = vec![GOAL];
        for steps in 0.. {
            for &cell in &here {
                self.steps[Self::at(cell)] = Some(steps);
            }
            let around = here
                .iter()
                .flat_map(|&cell| WAYS.map(|way| next(cell, way)));
            here = around
                .filter(|&cell| self.steps_from(cell) == Some(u32::MAX))
                .collect();
            if here.is_empty() {
                return;
            }
        }
    }

    /// How many steps it is from `cell` to the goal. There is no way from a wall.
    pub fn steps_from(&self, cell: Cell) -> Option<u32> {
        self.steps[Self::at(cell)]
    }

    pub fn is_open(&self, cell: Cell) -> bool {
        self.steps_from(cell).is_some()
    }
}

/// Which mazes a network walks through.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Mazes {
    /// The one that follows from this seed, in every episode.
    One(u32),
    /// Another one in each episode.
    Many,
}

/// The game: walk to the goal.
pub struct Walk {
    mazes: Mazes,
    pub maze: Maze,
    /// The way of the last step.
    heading: Cell,
    /// Every cell of the episode, from the first to the last.
    pub seen: Vec<Cell>,
}

impl Walk {
    pub fn new(mazes: Mazes) -> Self {
        Self {
            mazes,
            maze: Maze::new(0),
            heading: [1, 0],
            seen: vec![START],
        }
    }

    fn here(&self) -> Cell {
        self.seen[self.seen.len() - 1]
    }

    /// Writes what the network gets to see, from where it stands: whether there is a wall
    /// to the left, ahead and to the right, and then how much of the way to the goal is
    /// ahead, and how much of it to the right.
    fn show(&self, observation: &mut [f32]) {
        let (here, ahead) = (self.here(), self.heading);
        let wall = |way| f32::from(u8::from(!self.maze.is_open(next(here, way))));
        observation.copy_from_slice(&[
            wall(left(ahead)),
            wall(ahead),
            wall(right(ahead)),
            along(here, GOAL, ahead),
            along(here, GOAL, right(ahead)),
        ]);
    }

    /// The share of the way that was still missing where the walk came closest.
    fn missing(&self) -> f64 {
        let steps = |cell: &Cell| self.maze.steps_from(*cell).unwrap_or(u32::MAX);
        let closest = self.seen.iter().map(steps).min().unwrap_or(u32::MAX);
        f64::from(closest) / f64::from(steps(&START))
    }
}

/// Which output has the highest number: it says whether to go left, ahead, right or back.
pub fn highest(output: &[f32]) -> usize {
    let mut best = 0;
    for at in 1..4 {
        if output[at] > output[best] {
            best = at;
        }
    }
    best
}

/// The way that the output says, for somebody who goes `ahead`.
fn chosen(output: &[f32], ahead: Cell) -> Cell {
    [left(ahead), ahead, right(ahead), back(ahead)][highest(output)]
}

impl Environment for Walk {
    fn observation_len(&self) -> usize {
        5
    }

    fn max_steps(&self) -> u32 {
        MOST_STEPS
    }

    fn reset(&mut self, seed: u32, observation: &mut [f32]) -> Result<(), Fault> {
        self.maze = Maze::new(match self.mazes {
            Mazes::One(seed) => seed,
            Mazes::Many => seed,
        });
        self.heading = [1, 0];
        self.seen = vec![START];
        self.show(observation);
        Ok(())
    }

    fn step(&mut self, output: &[f32], observation: &mut [f32]) -> Result<Step, Fault> {
        self.heading = chosen(output, self.heading);
        let ahead = next(self.here(), self.heading);
        // Who runs into a wall stays where they are.
        let open = self.maze.is_open(ahead);
        self.seen.push(if open { ahead } else { self.here() });
        self.show(observation);

        // NEAT-AI makes an error of a reward below 0. So nothing is given for the goal, and
        // what is taken for not reaching it is how much of the way was missing.
        let terminated = self.here() == GOAL;
        let last = self.seen.len() > MOST_STEPS as usize;
        let reward = if last { -self.missing() } else { 0.0 };
        Ok(Step { reward, terminated })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use neat_ai::episodes::{End, play};
    use neat_ai::neat_core::Creature;

    /// Always follows the wall on the right.
    fn hand_on_the_wall(seen: &[f32; 5]) -> [f32; 4] {
        match seen.map(|number| number == 1.0) {
            [_, _, false, ..] => [0.0, 0.0, 1.0, 0.0],
            [_, false, ..] => [0.0, 1.0, 0.0, 0.0],
            [false, ..] => [1.0, 0.0, 0.0, 0.0],
            _ => [0.0, 0.0, 0.0, 1.0],
        }
    }

    #[test]
    fn a_maze_has_one_way_to_every_cell() {
        for seed in 0..100 {
            let maze = Maze::new(seed);
            let cells = (0..SIDE * SIDE).map(|at| [at % SIDE, at / SIDE]);
            let open: Vec<Cell> = cells.filter(|&cell| maze.is_open(cell)).collect();
            // 36 rooms and 35 doors, and a way from each to the goal.
            assert_eq!(open.len(), 71);
            for &cell in &open {
                assert!(cell.iter().all(|at| (1..SIDE - 1).contains(at)));
                let steps = maze.steps_from(cell).expect("a way");
                let nearer = WAYS.map(|way| maze.steps_from(next(cell, way)));
                let nearer = nearer.into_iter().flatten().filter(|&at| at < steps);
                assert_eq!(
                    nearer.count(),
                    usize::from(cell != GOAL),
                    "{seed}: {cell:?}"
                );
            }
        }
    }

    #[test]
    fn a_maze_follows_from_its_seed() {
        assert_eq!(Maze::new(3), Maze::new(3));
        assert_ne!(Maze::new(3), Maze::new(4));
        let (mut one, mut many) = (Walk::new(Mazes::One(3)), Walk::new(Mazes::Many));
        for walk in [&mut one, &mut many] {
            walk.reset(7, &mut [0.0; 5]).expect("a start");
        }
        assert_eq!((one.maze, many.maze), (Maze::new(3), Maze::new(7)));
    }

    #[test]
    fn a_network_sees_from_where_it_stands() {
        let mut walk = Walk::new(Mazes::Many);
        let mut seen = [0.0; 5];
        walk.reset(1, &mut seen).expect("a start");
        // It looks to the right in the corner at the top. The goal is as far to the right
        // as down.
        let wall = |cell| f32::from(u8::from(!walk.maze.is_open(cell)));
        assert_eq!(seen, [1.0, wall([2, 1]), wall([1, 2]), 0.5, 0.5]);
        // It turns to the wall behind it, and stays where it is.
        let step = walk.step(&[0.0, 0.0, 0.0, 1.0], &mut seen).expect("a step");
        assert_eq!((step.reward, step.terminated), (0.0, false));
        assert_eq!(walk.seen, [START, START]);
        let wall = |cell| f32::from(u8::from(!walk.maze.is_open(cell)));
        assert_eq!(seen, [wall([1, 2]), 1.0, 1.0, -0.5, -0.5]);
    }

    #[test]
    fn the_highest_number_decides() {
        let ahead = [0, -1];
        let ways = [[-1, 0], [0, -1], [1, 0], [0, 1]];
        for (at, way) in ways.into_iter().enumerate() {
            let mut output = [0.1; 4];
            output[at] = 0.2;
            assert_eq!(chosen(&output, ahead), way);
        }
    }

    #[test]
    fn a_hand_on_the_wall_leads_to_every_goal() {
        let mut walk = Walk::new(Mazes::Many);
        for seed in 0..1000 {
            let mut seen = [0.0; 5];
            walk.reset(seed, &mut seen).expect("a start");
            let mut steps = 0;
            loop {
                let step = walk.step(&hand_on_the_wall(&seen), &mut seen);
                let step = step.expect("a step");
                steps += 1;
                assert_eq!(step.reward, 0.0);
                if step.terminated {
                    break;
                }
            }
            assert!(steps <= 140, "{seed}: {steps}");
        }
    }

    #[test]
    fn what_is_taken_is_the_way_that_was_missing() {
        // This network always says "ahead", and so it stops at the first wall.
        let mut network = Creature::new(5, 4, &mut || 0.5).expect("a network");
        let mut structure = network.export();
        for synapse in &mut structure.synapses {
            synapse.weight = 0.0;
        }
        for (at, neuron) in structure.neurons.iter_mut().enumerate() {
            neuron.bias = if at == 1 { 1.0 } else { -1.0 };
        }
        network.replace_structure(structure);
        let mut walk = Walk::new(Mazes::Many);
        for seed in 0..20 {
            let episode = play(&mut walk, &network, seed).expect("an episode");
            assert!(!matches!(episode.end, End::Terminated));
            let closest = walk
                .seen
                .iter()
                .filter_map(|&cell| walk.maze.steps_from(cell));
            let all = walk.maze.steps_from(START).expect("a way");
            let missing = f64::from(closest.min().expect("a cell")) / f64::from(all);
            assert_eq!(episode.trial.reward, -missing);
            assert!(missing > 0.0 && missing <= 1.0);
        }
    }
}
