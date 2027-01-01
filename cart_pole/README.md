# 🎢 Cart-Pole: learning by playing

The examples before this one learn from a table of questions with their answers. Here nobody knows
the answers. A pole stands on a cart, and a network pushes the cart to the left or to the right,
fifty times a second, so that the pole stays up. All it ever hears is how long that went well.

![The champion keeps the pole up](../docs/screenshots/cart_pole.svg)

This is called reinforcement learning, and balancing a pole is its classic first task.

## The game

The network sees four numbers and gives one:

| Number   | What it is                                                         |
| -------- | ------------------------------------------------------------------ |
| Input 0  | how far the cart is from the middle of the track, in metres        |
| Input 1  | how fast the cart moves, in metres per second                      |
| Input 2  | how far the pole leans, in radians                                 |
| Input 3  | how fast the pole falls, in radians per second                     |
| Output 0 | above 0 pushes the cart to the right, anything else pushes it left |

An episode starts a little off balance. It is lost when the pole leans more than 12 degrees or the
cart is more than 2.4 m from the middle, and it is over after 500 steps, which is ten seconds.

In calm air one of the first sixty networks can often do that already, by luck. So there is wind: in
three of ten steps a gust of 18 newtons pushes the cart to one side or the other, and the network
has only 10 newtons of its own.

## What happens

1. **The game** is in [`cart.rs`](cart.rs). NEAT-AI plays anything that is an `Environment`, which
   can start an episode, and take a step with what a network said. Everything that is random in an
   episode follows from a seed.
2. **Evolve.** The first network has four inputs, one output, no hidden neurons and random weights.
   In every generation each of the 60 networks plays the same thirty episodes, and the next
   generation plays thirty others. The error of a network is the share of the steps that it lost.
   Evolution stops when the best one loses at most 4%, and so keeps the pole up for 480 of the 500
   steps.
3. **Check** the champion with a thousand episodes that it has not played before.
4. **Draw** how the networks got better, and a film of the champion.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example cart_pole
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes less than a second.

## What you will see

```text
🎢 Cart-Pole: learning by playing

Generation   Steps of 500   Neurons   Synapses
         1              9         5          4
         2             10         6          6
         5            227         6          5
         7            494         6          6

In 1000 episodes that it had not played before:
  the champion kept the pole up for 457 steps on average,
  and in 839 of them to the end.

The champion, a chart and a film of it are in .cart-pole.
```

Read it like this:

- The best of the first networks loses the pole after 9 steps. Seven generations later the best one
  keeps it up nearly all the time.
- It needs hardly any structure. The champion has one hidden neuron, which does little. The rest is
  about this sum: push to the right when 0.5 × place + 0.4 × speed + 1.9 × lean + 0.5 × fall is
  above 0.
- **494 and 457 are both right.** Sixty networks played thirty episodes, and the best of them was
  good and also lucky. The luck is gone in episodes that it has not played before. What a champion
  can really do shows only there.

On the same computer the runs are always the same. Another kind of processor rounds some numbers
differently, and can take evolution another way.

### How the networks learned

`progress.svg` has the share of the steps that the best network lost, after 1, 2, 5, 10, 20, 50 and
so on generations, and after the last one:

![The best network loses 98% of the steps at first and about 1% after seven generations](../docs/screenshots/cart_pole/progress.svg)

## The files

Everything is in `.cart-pole`, which git ignores:

- `champion.json`: the network.
- `progress.svg` and `film.svg`: the pictures. The film is the first of the thousand episodes.

## Things to try

These are in [`cart_pole.rs`](cart_pole.rs) and [`cart.rs`](cart.rs):

- Change `"seed"`. Some runs need one generation and others more than a hundred.
- Set `episodesPerCreature` to 1. Evolution is done much sooner, because one episode is easy to win
  by luck. What does the check say of such a champion?
- Set it to 200 and `targetError` to 0.01. Is the champion any better in new episodes, and is it
  worth the time?
- Set `WIND` to 0. How good is the best of the first networks now?
- Write a game of your own. All that NEAT-AI needs is the four functions of `Environment`.
