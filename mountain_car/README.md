# 🚗 Mountain Car: when the way there leads away first

A car stands in a valley, and a flag on the hill to its right. The engine is too weak to drive up
there. The car has to roll back up the other hill first, again and again, until it has swung high
enough. Nobody tells the networks. They only hear how high they got.

![The champion swings back and forth until it reaches the flag](../docs/screenshots/mountain_car.svg)

This is a classic task of reinforcement learning. [Cart-Pole](../cart_pole/README.md) explains what
that is, and is the easier one to start with.

## The game

The network sees two numbers and gives three:

| Number   | What it is                                                             |
| -------- | ---------------------------------------------------------------------- |
| Input 0  | where the car is, from -1.2 at the wall on the left to 0.6             |
| Input 1  | how fast it drives, from -0.07 to 0.07 a step, and below 0 to the left |
| Output 0 | the engine pushes to the left, if this is the highest number           |
| Output 1 | the engine does nothing, if this is the highest number                 |
| Output 2 | the engine pushes to the right, if this is the highest number          |

An episode starts at rest, somewhere near the bottom of the valley. It is won when the car reaches
the flag at 0.5, and over after 200 steps. Where the hill is steepest it pulls two and a half times
as strongly as the engine pushes.

## What to tell a network that lost

At first no network reaches the flag. If all of them hear only "you lost", evolution cannot tell
which ones came closer. So they need a hint, and a hint can lead astray.

"How close to the flag did you get?" looks like the right question. But the closest that a car gets
without swinging is by driving to the right all the time. A network that begins to swing does worse
at first. So this hint rewards exactly the wrong habit.

The networks here hear how high they got, **on either side**. Rolling back up the left hill counts
as much, and every higher swing is better than the one before.

Each hint had 36 runs of at most 300 generations, which differ in the seed:

| What the networks hear         | Runs that took more than 100 generations | Runs that never got there |
| ------------------------------ | ---------------------------------------- | ------------------------- |
| how high they got              | 3                                        | 0                         |
| how close to the flag they got | 9                                        | 1                         |
| only that they lost            | 12                                       | 4                         |

## What happens

1. **The game** is in [`car.rs`](car.rs). NEAT-AI plays anything that is an `Environment`, which can
   start an episode, and take a step with what a network said.
2. **Evolve.** The first network has two inputs, three outputs, no hidden neurons and random
   weights. In every generation each of the 60 networks plays the same thirty episodes, and the next
   generation plays thirty others. The error is how much higher the flag is than the car ever was,
   and 0 for an episode that reached it. Evolution stops when the best network reaches the flag in
   all thirty.
3. **Check** the champion with a thousand episodes that it has not played before.
4. **Draw** how the networks got better, and a film of the champion.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example mountain_car
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes less than a second.

## What you will see

```text
🚗 Mountain Car: when the way there leads away first

Generation   Climb missing   Neurons   Synapses
         1           0.510         5          6
         2           0.305         5          6
         5           0.118         5          5
        10           0.048         6          9
        13           0.000         6          9

In 1000 episodes that it had not played before:
  the champion reached the flag in 1000,
  after 137 of the 200 steps on average.

The champion, a chart and a film of it are in .mountain-car.
```

Read it like this:

- **Climb missing** is the error. The flag is 0.90 above the bottom of the valley. A car that always
  drives to the right misses 0.76 of that, and the best of the first networks 0.51.
- The champion has found the trick: it pushes the way that the car rolls already, as one does on a
  swing. Near the bottom it pushes left when the car rolls left, and right when it rolls right. Once
  it is over the steepest part of the right hill and fast enough, it lets the car roll.
- A rule written by hand, "always push the way that the car rolls", needs 129 steps on average. The
  champion needs 137, and nobody told it the rule.

On the same computer the runs are always the same. Another kind of processor rounds some numbers
differently, and can take evolution another way.

### How the networks learned

`progress.svg` has how much of the climb the best network missed, after 1, 2, 5, 10, 20, 50 and so
on generations, and after the last one. Nothing missing is drawn as 0.001:

![The best network misses 0.51 of the climb at first, 0.12 after five generations and nothing after thirteen](../docs/screenshots/mountain_car/progress.svg)

## The files

Everything is in `.mountain-car`, which git ignores:

- `champion.json`: the network.
- `progress.svg` and `film.svg`: the pictures. The film is the first of the thousand episodes.

## Things to try

These are in [`mountain_car.rs`](mountain_car.rs) and [`car.rs`](car.rs):

- Give the hint that leads astray: in `step`, take the place that is furthest to the right, less
  `FLAG`, as the reward. What does the best network do after ten generations? Try seed 5.
- Change `"seed"`. Some champions reach the flag just in time in the thirty episodes that they
  played. In how many of the thousand new ones do they?
- Take something away for every step that an episode took. Does the champion get faster?
- Make the engine weaker. How many swings does it take now?
