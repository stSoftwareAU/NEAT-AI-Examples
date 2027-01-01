# 🗺️ Maze Navigation: has it learned the maze, or how to walk through mazes?

A network walks through a maze, and sees no more than the walls next to it and where the goal is.
One network learns in a single maze, and one in thirty. Both come to walk through the mazes that
they learned in. Then both are put into a thousand mazes that they have never been in. The first one
finds the goal of 61, and the other one of all thousand.

![Two walks through the same new maze. The network that learned in one maze walks up and down until its steps are used up. The one that learned in thirty follows the walls to the goal](../docs/screenshots/maze_navigation.svg)

This is a task of reinforcement learning. [Cart-Pole](../cart_pole/README.md) explains what that is,
and is the easiest one to start with.

## The game

A maze has 13 × 13 cells, and there is exactly one way from each open cell to each other. Every walk
starts in the corner at the top left, and the goal is in the corner at the bottom right. The network
looks from where it stands, in the way that it went last, like the snake in
[Snake](../snake_game/README.md). It sees five numbers and gives four:

| Number   | What it is                                                                  |
| -------- | --------------------------------------------------------------------------- |
| Input 0  | 1 if the next cell on the left is a wall, and 0 if not                      |
| Input 1  | the same, ahead                                                             |
| Input 2  | the same, on the right                                                      |
| Input 3  | how much of the way to the goal is ahead, and below 0 if the goal is behind |
| Input 4  | how much of it is on the right, and below 0 if the goal is on the left      |
| Output 0 | a step to the left, if this is the highest number                           |
| Output 1 | a step ahead, if this is the highest number                                 |
| Output 2 | a step to the right, if this is the highest number                          |
| Output 3 | a step back, if this is the highest number                                  |

Who walks into a wall turns to it, and stays in the same cell. A walk ends at the goal, or after 200
steps. The network has no map, and no memory of where it has been.

## Learning by heart

Evolution only knows what a network does in the mazes that it is tried in. In a single maze, going
towards the goal at each fork may happen to be right, and there are many more ways to be right by
chance than rules that hold for every maze. The network that comes out has learned the maze, not how
to walk through mazes.

The error doesn't tell. It falls to nothing for both networks:

![The best network that learns in one maze misses nothing of the way after fourteen generations. The one that learns in thirty mazes needs 33](../docs/screenshots/maze_navigation/progress.svg)

Only mazes that the networks have not learned in can tell the two apart. So each of these runs was
checked in a thousand new ones. There were 24 of each kind, which differ in the seed, and in the
single maze too. None had more than 200 generations:

| What came out of the 24 runs                           | one maze | thirty mazes |
| ------------------------------------------------------ | -------- | ------------ |
| networks that reach the goals of their own mazes       | 20       | 14           |
| networks that reach the goal of over 800 new mazes     | 0        | 14           |
| networks that reach the goal of all 1000 new mazes     | 0        | 3            |
| new mazes that the network in the middle walks through | 216      | 908          |

The same holds for everything that learns from examples, and not just for mazes: keep some that it
has not learned from, and check it with those.

## What happens

1. **The mazes** and the game are in [`maze.rs`](maze.rs). NEAT-AI plays anything that is an
   `Environment`, which can start an episode, and take a step with what a network said.
2. **Evolve** twice. Everything is the same but the mazes. The first network has five inputs, four
   outputs, no hidden neurons and random weights. In every generation each of the 60 networks walks
   through the same thirty mazes, or thirty times through the single one. A network that doesn't
   reach the goal has an error: how much of the way was still missing where it came closest. The way
   is the one through the maze, and not the one through the walls. Evolution stops when the best
   network reaches every goal.
3. **Check** both champions in a thousand new mazes, and look at what the better one does.
4. **Draw** how the networks got better, and a film of both champions in the same new maze.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example maze_navigation
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes a few seconds.

## What you will see

```text
🗺️ Maze Navigation: has it learned the maze, or how to walk through mazes?

Learned in     Generations   Reaches the goal of 1000 new mazes
one maze                14        61
thirty mazes            33      1000

What the one from thirty mazes does, in 16 directions of the goal:
Wall on the left   ahead   on the right   Goes left   on   right   back
               -       -              -          15    1       0      0
               -       -            yes          16    0       0      0
               -     yes              -          16    0       0      0
               -     yes            yes          16    0       0      0
             yes       -              -           0   16       0      0
             yes       -            yes           0   16       0      0
             yes     yes              -           0    0      16      0
             yes     yes            yes           0    0      16      0
It needs 58 steps to the goal on average.

Both champions, a chart and a film of them are in .maze-navigation.
```

Read it like this:

- **The table of walls** is all that the better network does. Is there no wall on its left? Then it
  goes left. Is there one, and none ahead? Then it goes on. Otherwise it turns right. That is a rule
  which people have known for long: keep your left hand on the wall, and you get to the end of every
  maze without loops. Nobody told the network. It also found out that it does not need to know where
  the goal is: it looks at that in one case of 128 only.
- **58 steps** is more than the shortest way, which has 39 on average. A hand on the wall goes into
  every dead end on its side, and out again.

On the same computer the runs are always the same. Another kind of processor rounds some numbers
differently, and can take evolution another way.

## The files

Everything is in `.maze-navigation`, which git ignores:

- `one.json` and `thirty.json`: the networks.
- `progress.svg` and `film.svg`: the pictures. The film shows the first of the thousand new mazes.

## Things to try

These are in [`maze_navigation.rs`](maze_navigation.rs) and [`maze.rs`](maze.rs):

- Set `"episodesPerCreature"` to 3 or to 10. How many mazes are enough to find a rule?
- Take out some walls in the middle of each maze, so that there are loops. Does a hand on the wall
  still get there?
- Remove `"fixedSeedSet"`, so that every generation has thirty other mazes.
- Change the seeds. Seed 6 is a lucky one: for the network from thirty mazes, one run of eight finds
  a rule that holds for every maze.
