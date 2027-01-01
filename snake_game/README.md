# 🐍 Snake: whose eyes does a network look through?

A snake has to find food, without running into a wall or into itself. What a network sees of the
board decides how fast it learns that. Here it looks from the snake's own head: what is ahead, to
the left and to the right. So what it learns about one wall holds for all four.

![The champion goes from one piece of food to the next, and grows with each](../docs/screenshots/snake_game.svg)

This is a task of reinforcement learning. [Cart-Pole](../cart_pole/README.md) explains what that is,
and is the easiest one to start with.

## The game

The board has 12 × 12 cells. The snake is three cells long at first. It grows by one cell with each
piece of food, and the next piece appears on an empty cell somewhere else. The network sees five
numbers and gives three:

| Number   | What it is                                                                  |
| -------- | --------------------------------------------------------------------------- |
| Input 0  | how near something is to the left: 1 in the next cell, 1/2 in the one after |
| Input 1  | the same, ahead                                                             |
| Input 2  | the same, to the right                                                      |
| Input 3  | how much of the way to the food is ahead, and below 0 if the food is behind |
| Input 4  | how much of it is to the right, and below 0 if the food is to the left      |
| Output 0 | the snake turns left, if this is the highest number                         |
| Output 1 | the snake goes on, if this is the highest number                            |
| Output 2 | the snake turns right, if this is the highest number                        |

"Something" is a wall or a part of the snake itself. An episode is won with 20 pieces of food. It is
lost when the snake runs into something, or finds no food for 100 steps.

## What to show a network

The same board can be shown in many ways. Two choices matter here:

- **From where?** On a map, up is always up. A network then has to learn about the wall at the top,
  at the bottom, on the left and on the right, each for itself. From the snake's own head there is
  just one thing to learn: when something is ahead, turn.
- **How far, or how near?** "Eleven cells are free" and "ten cells are free" are as different as
  "one is free" and "none is". But only the second pair is about life and death. 1 divided by the
  distance makes much of what is near, and little of what is far.

Each way had 36 runs of at most 200 generations, which differ in the seed. In this many of them the
champion found at least ten pieces of food on average in 300 new episodes:

| What the network sees                            | from the snake's own head | on a map |
| ------------------------------------------------ | ------------------------- | -------- |
| how near things are, and where to the food       | 26 of 36                  | 1 of 36  |
| how many cells are free, and how far to the food | 8 of 36                   | 0 of 36  |

On the map the network sees four directions instead of three, and has an output for each.

## What happens

1. **The game** is in [`snake.rs`](snake.rs). NEAT-AI plays anything that is an `Environment`, which
   can start an episode, and take a step with what a network said. What the network says decides
   what it sees next, so there is no file of examples to learn from.
2. **Evolve.** The first network has five inputs, three outputs, no hidden neurons and random
   weights. In every generation each of the 60 networks plays the same ten episodes, and the next
   generation plays ten others. The error is the share of the food that was missing. Evolution stops
   when the best network misses at most one piece of the twenty on average.
3. **Check** the champion with a thousand episodes that it has not played before, and that go on
   until the snake dies.
4. **Draw** how the networks got better, and a film of the champion.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example snake_game
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes a few seconds.

## What you will see

```text
🐍 Snake: whose eyes does a network look through?

Generation   Food found   Neurons   Synapses
         1          0.3         8         14
         2          0.4         8         15
         5          0.9         8         15
        10          2.6         8         15
        20          2.7        11         23
        50         12.4        10         23
       100         17.8        12         30
       116         19.6        13         29

In 1000 episodes that it had not played before, until the snake died:
  the champion found 20.4 pieces of food on average,
  4 in the worst episode and 35 in the best.

The champion, a chart and a film of it are in .snake-game.
```

Read it like this:

- **Food found** is what the best network of the generation found, of the twenty pieces. The first
  networks find next to nothing.
- A rule written by hand, "go towards the food, unless something is in the next cell", finds 20.6
  pieces on average. The champion is as good, and nobody told it the rule.
- In two episodes of three the champion dies of a mistake: it runs into something though another way
  was free. In one of six it had shut itself in, because it sees only three lines from its head, and
  not the shape of its own body. In the others it found no food for 100 steps.

On the same computer the runs are always the same. Another kind of processor rounds some numbers
differently, and can take evolution another way.

### How the networks learned

`progress.svg` has the share of the food that the best network missed, after 1, 2, 5, 10, 20, 50 and
so on generations, and after the last one:

![The best network misses nearly all of the food for twenty generations, a third after fifty, and a fiftieth after 116](../docs/screenshots/snake_game/progress.svg)

## The files

Everything is in `.snake-game`, which git ignores:

- `champion.json`: the network.
- `progress.svg` and `film.svg`: the pictures. The film is the first of the thousand episodes, up to
  its twentieth piece of food.

## Things to try

These are in [`snake_game.rs`](snake_game.rs) and [`snake.rs`](snake.rs):

- Show the network the map: in `seen`, take the ways `[0, -1]`, `[1, 0]` and so on instead of the
  ones of a turn. What else has to change?
- Let it see its own tail, or how long it is. Does it live longer?
- Raise `ENOUGH` to 40. Does the champion make fewer mistakes?
- Change `"seed"`. Seed 9 is a quick one. Three of four runs need more than 200 generations to miss
  at most one piece.
