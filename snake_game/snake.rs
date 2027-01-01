//! Snake, as a game that a network can play.

use std::collections::VecDeque;

use neat_ai::episodes::{Environment, Fault, Step};
use neat_ai::random::Numbers;

/// The board has this many cells on each side.
pub const SIDE: i32 = 12;

/// An episode is won with this many pieces of food.
pub const ENOUGH: u32 = 20;

/// The snake starves when it finds no food for this many steps.
const PATIENCE: u32 = 100;

/// A cell, or a way from one cell to another: how far to the right, and how far down.
pub type Cell = [i32; 2];

/// Where the snake can go: it cannot turn round.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Turn {
    Left,
    Ahead,
    Right,
}

const EVERY: [Turn; 3] = [Turn::Left, Turn::Ahead, Turn::Right];

/// What a step came to.
#[derive(Debug, Clone, Copy, PartialEq)]
enum Went {
    On,
    Ate,
    /// Into a wall, or into itself.
    Crashed,
}

/// The board at one moment.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Board {
    /// The cells of the snake, and its head first.
    pub snake: VecDeque<Cell>,
    /// The way that the head went last.
    pub heading: Cell,
    pub food: Cell,
}

impl Board {
    /// A snake of three cells in the middle, which goes to the right.
    fn new(food: f64) -> Self {
        let mut board = Self {
            snake: [[7, 6], [6, 6], [5, 6]].into(),
            heading: [1, 0],
            food: [0, 0],
        };
        board.put_food(food);
        board
    }

    /// Puts food on an empty cell. `chance` is at least 0 and below 1, and says on which.
    fn put_food(&mut self, chance: f64) {
        let cells = (0..SIDE * SIDE).map(|at| [at % SIDE, at / SIDE]);
        let empty: Vec<Cell> = cells.filter(|&cell| self.is_empty(cell)).collect();
        if let Some(&cell) = empty.get((chance * empty.len() as f64) as usize) {
            self.food = cell;
        }
    }

    /// Whether the snake can go to `cell`.
    fn is_empty(&self, cell: Cell) -> bool {
        cell.iter().all(|at| (0..SIDE).contains(at)) && !self.snake.contains(&cell)
    }

    /// The way that the snake goes after `turn`.
    fn way(&self, turn: Turn) -> Cell {
        let [right, down] = self.heading;
        match turn {
            Turn::Left => [down, -right],
            Turn::Ahead => [right, down],
            Turn::Right => [-down, right],
        }
    }

    fn go(&mut self, turn: Turn) -> Went {
        self.heading = self.way(turn);
        let head = next(self.snake[0], self.heading);
        let ate = head == self.food;
        if !ate {
            // The tail leaves its cell first, so the head can go there.
            self.snake.pop_back();
        }
        if !self.is_empty(head) {
            return Went::Crashed;
        }
        self.snake.push_front(head);
        if ate { Went::Ate } else { Went::On }
    }

    /// What the snake sees, from its own head.
    ///
    /// First how near the next wall, or the next part of itself, is to the left, ahead and
    /// to the right: 1 if it is in the next cell, 1/2 after one empty cell, 1/3 after two,
    /// and so on. Then where the food is: how much of the way there is ahead, and how much
    /// of it to the right. Both are below 0 if it is behind, or to the left.
    pub fn seen(&self) -> [f32; 5] {
        let head = self.snake[0];
        let near = EVERY.map(|turn| {
            let way = self.way(turn);
            let (mut cell, mut steps) = (next(head, way), 1.0);
            while self.is_empty(cell) {
                (cell, steps) = (next(cell, way), steps + 1.0);
            }
            1.0 / steps
        });
        let [right, down] = [self.food[0] - head[0], self.food[1] - head[1]];
        let far = (right.abs() + down.abs()).max(1) as f32;
        let along = |way: Cell| (right * way[0] + down * way[1]) as f32 / far;
        [
            near[0],
            near[1],
            near[2],
            along(self.way(Turn::Ahead)),
            along(self.way(Turn::Right)),
        ]
    }
}

fn next(cell: Cell, way: Cell) -> Cell {
    [cell[0] + way[0], cell[1] + way[1]]
}

/// The game: eat.
pub struct Snake {
    board: Board,
    chance: Numbers,
    /// The episode is won after this many pieces of food.
    enough: u32,
    pub eaten: u32,
    /// Steps since the last food.
    hungry: u32,
    /// Every moment of the episode, for the picture.
    pub film: Vec<Board>,
}

impl Snake {
    pub fn new(enough: u32) -> Self {
        Self {
            board: Board::default(),
            chance: Numbers::new(Some(0)),
            enough,
            eaten: 0,
            hungry: 0,
            film: Vec::new(),
        }
    }
}

/// The snake goes where the output with the highest number says.
fn chosen(output: &[f32]) -> Turn {
    if output[0] > output[1] && output[0] > output[2] {
        Turn::Left
    } else if output[2] > output[1] {
        Turn::Right
    } else {
        Turn::Ahead
    }
}

impl Environment for Snake {
    fn observation_len(&self) -> usize {
        5
    }

    /// No episode gets there: the snake eats, or starves before.
    fn max_steps(&self) -> u32 {
        self.enough * PATIENCE
    }

    fn reset(&mut self, seed: u32, observation: &mut [f32]) -> Result<(), Fault> {
        self.chance = Numbers::new(Some(seed));
        self.board = Board::new(self.chance.next());
        (self.eaten, self.hungry) = (0, 0);
        self.film = vec![self.board.clone()];
        observation.copy_from_slice(&self.board.seen());
        Ok(())
    }

    fn step(&mut self, output: &[f32], observation: &mut [f32]) -> Result<Step, Fault> {
        let went = self.board.go(chosen(output));
        self.hungry += 1;
        if went == Went::Ate {
            (self.eaten, self.hungry) = (self.eaten + 1, 0);
            self.board.put_food(self.chance.next());
        }
        if went != Went::Crashed {
            self.film.push(self.board.clone());
            observation.copy_from_slice(&self.board.seen());
        }
        let won = self.eaten == self.enough;
        let terminated = won || went == Went::Crashed || self.hungry == PATIENCE;
        // NEAT-AI makes an error of a reward below 0. So nothing is given for the food, and
        // what is taken at the end is how much of it is missing.
        let missed = f64::from(self.enough - self.eaten) / f64::from(self.enough);
        let reward = if terminated { -missed } else { 0.0 };
        Ok(Step { reward, terminated })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn board(snake: &[Cell], heading: Cell, food: Cell) -> Board {
        let snake = snake.iter().copied().collect();
        Board {
            snake,
            heading,
            food,
        }
    }

    #[test]
    fn a_snake_moves_and_grows_when_it_eats() {
        let mut at = board(&[[7, 6], [6, 6], [5, 6]], [1, 0], [7, 5]);
        assert_eq!(at.clone().go(Turn::Ahead), Went::On);
        // Up is to the left of a snake that goes to the right.
        assert_eq!(at.go(Turn::Left), Went::Ate);
        assert_eq!(at.snake, [[7, 5], [7, 6], [6, 6], [5, 6]]);
        assert_eq!(at.go(Turn::Right), Went::On);
        assert_eq!(at.snake, [[8, 5], [7, 5], [7, 6], [6, 6]]);
    }

    #[test]
    fn walls_and_its_own_body_stop_it() {
        let mut at = board(&[[11, 0], [10, 0]], [1, 0], [0, 9]);
        assert_eq!(at.clone().go(Turn::Ahead), Went::Crashed);
        assert_eq!(at.clone().go(Turn::Left), Went::Crashed);
        assert_eq!(at.go(Turn::Right), Went::On);

        // A loop of five: the head hits the fourth cell.
        let snake = [[5, 5], [5, 6], [4, 6], [4, 5], [4, 4]];
        let at = board(&snake, [0, -1], [0, 9]);
        assert_eq!(at.clone().go(Turn::Left), Went::Crashed);
        // Without the last one, the fourth is the tail, which makes room.
        let at = board(&snake[..4], [0, -1], [0, 9]);
        assert_eq!(at.clone().go(Turn::Left), Went::On);
    }

    #[test]
    fn food_is_on_an_empty_cell() {
        let mut at = board(&[[1, 0], [0, 0]], [1, 0], [0, 0]);
        at.put_food(0.0);
        assert_eq!(at.food, [2, 0]);
        at.put_food(0.9999);
        assert_eq!(at.food, [11, 11]);
        let full = (0..144).map(|at| [at % SIDE, at / SIDE]);
        at.snake = full.collect();
        at.put_food(0.5);
        assert_eq!(at.food, [11, 11]);
    }

    #[test]
    fn a_snake_sees_from_its_own_head() {
        // To the left is a wall, ahead are two empty cells, and to the right is the body.
        let snake = [[9, 0], [8, 0], [8, 1], [9, 1]];
        let at = board(&snake, [1, 0], [6, 1]);
        assert_eq!(at.seen(), [1.0, 1.0 / 3.0, 1.0, -0.75, 0.25]);

        // The same board, turned round by a quarter, looks the same.
        let turned = |[right, down]: Cell| [11 - down, right];
        let at = board(&snake.map(turned), [0, 1], turned([6, 1]));
        assert_eq!(at.seen(), [1.0, 1.0 / 3.0, 1.0, -0.75, 0.25]);
    }

    #[test]
    fn the_highest_number_decides() {
        let cases = [[3.0, 1.0, 2.0], [1.0, 3.0, 2.0], [1.0, 2.0, 3.0]];
        assert_eq!(cases.map(|output| chosen(&output)), EVERY);
    }

    /// Plays an episode, with `steer` as the player. Gives the sum of the rewards too.
    fn episode(seed: u32, steer: impl Fn(&[f32]) -> Turn) -> (Snake, f64) {
        let (mut game, mut seen, mut total) = (Snake::new(ENOUGH), [0.0; 5], 0.0);
        game.reset(seed, &mut seen).expect("it starts");
        for _ in 0..game.max_steps() {
            let output = EVERY.map(|one| f32::from(u8::from(one == steer(&seen))));
            let step = game.step(&output, &mut seen).expect("a step");
            total += step.reward;
            if step.terminated {
                return (game, total);
            }
        }
        panic!("the episode never ended");
    }

    #[test]
    fn an_episode_follows_from_its_seed() {
        let first = |seed| episode(seed, |_| Turn::Ahead).0.film[0].clone();
        assert_eq!(first(1), first(1));
        assert_ne!(first(1).food, first(2).food);
    }

    #[test]
    fn what_is_missing_is_taken() {
        for seed in 0..100 {
            // Four steps to the wall, and maybe a piece of food on the way.
            let (game, total) = episode(seed, |_| Turn::Ahead);
            assert_eq!(game.film.len(), 5);
            assert_eq!(total, -f64::from(20 - game.eaten) / 20.0);
        }
        // Round and round: it starves, 100 steps after it ate last.
        let starves = |seed| episode(seed, |_| Turn::Left).0;
        assert!((0..100).any(|seed| starves(seed).film.len() == 101));
    }

    #[test]
    fn a_simple_rule_wins_now_and_then() {
        // Go to the food, unless something is in the way.
        let rule = |seen: &[f32]| {
            let worth = |turn: &Turn| match turn {
                Turn::Left => -seen[4] - 2.0 * f32::from(u8::from(seen[0] == 1.0)),
                Turn::Ahead => seen[3] - 2.0 * f32::from(u8::from(seen[1] == 1.0)),
                Turn::Right => seen[4] - 2.0 * f32::from(u8::from(seen[2] == 1.0)),
            };
            let best = EVERY
                .into_iter()
                .max_by(|a, b| worth(a).total_cmp(&worth(b)));
            best.expect("three")
        };
        let played = (0..100).map(|seed| episode(seed, rule));
        let played: Vec<_> = played.collect();
        let won = played.iter().filter(|(game, _)| game.eaten == ENOUGH);
        assert!(won.clone().count() > 20);
        assert!(won.clone().all(|(_, total)| *total == 0.0));
    }
}
