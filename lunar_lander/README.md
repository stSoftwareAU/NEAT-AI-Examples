# 🚀 Lunar Lander: where to start from

A lander falls towards the moon. It has to come down gently, upright and on the pad. Evolution that
starts from one random network, as in most of the other examples, never learned it in sixty
generations. The same evolution lands nearly every time when it starts from the best of a thousand
random networks.

![A lander falls towards the moon, leans to the side, slows down with its big engine and comes to the ground on the pad](../docs/screenshots/lunar_lander.svg)

This is a task of reinforcement learning. [Cart-Pole](../cart_pole/README.md) explains what that is,
and is the easiest one to start with.

## The game

The lander starts 60 to 100 metres up, and already drifts and leans a little. The pad is 16 metres
wide, and somewhere else in every flight. The network looks ten times a second. It sees six numbers
and gives two, each between -1 and 1:

| Number   | What it is                                                                     |
| -------- | ------------------------------------------------------------------------------ |
| Input 0  | how far the lander is to the right of the pad, in units of 25 metres           |
| Input 1  | how high it is, in units of 50 metres                                          |
| Input 2  | how fast it moves to the right, in units of 5 metres per second                |
| Input 3  | how fast it rises, in the same units. It is below 0 when the lander falls      |
| Input 4  | how far it leans to the left, in units of half a radian, which are 29 degrees  |
| Input 5  | how fast it turns to the left, in radians per second                           |
| Output 0 | the big engine at the bottom burns from 0.5 on                                 |
| Output 1 | a small engine turns the lander left from 0.5 on, and right from -0.5 downward |

There is no engine that pushes sideways. To get to the pad the lander has to lean towards it, burn
the big engine, lean the other way to get rid of its speed, and stand upright again. A landing is at
most two metres per second fast, both down and sideways, and the lander leans by 11 degrees at most.

## Falling is easy to learn

Most random networks turn the lander over, and then it tumbles. 854 of a thousand did that in at
least half of their flights, and only three landed even once in ten. Evolution changes a network a
little and keeps what is better. For a network that tumbles, the easiest way to do less harm is to
leave all the engines off and fall straight down. After sixty generations that came from one random
network, eight of 24 champions burned their big engine for a second at most, and four of those next
to never. Falling is better than what is around it, and still far from a landing: an engine helps
only who also turns it off in time and stays upright.

A few random networks are on a better way from the start. Nobody knows which, but it is cheap to
find out: let many fly, and keep the best. That costs a thousand networks ten flights each, which is
as much as eight generations of evolution, and takes a fraction of a second.

Each of these numbers comes from 24 runs, which differ only in the seed:

| The evolution started from      | generations | runs that came to land 20 times of 20 | 1000 new flights: landings of the run in the middle |
| ------------------------------- | ----------- | ------------------------------------- | --------------------------------------------------- |
| one random network              | 60          | 0                                     | 0                                                   |
| one random network              | 200         | 5                                     | 12                                                  |
| sixty random networks           | 60          | 13                                    | 813                                                 |
| the best sixty of a thousand    | 60          | 21                                    | 928                                                 |
| no evolution, the best of those | 0           | 0                                     | 481                                                 |

So sixty different networks already do much better than sixty copies of one, and it is worth looking
for good ones. The last line shows that looking alone isn't enough. But evolution makes a good
network of a lucky one quickly: eleven of the runs needed no more than five generations.

![The best network that came from one random network still crashes after sixty generations. The one that came from the best sixty of a thousand lands all twenty times after 15](../docs/screenshots/lunar_lander/progress.svg)

## What happens

1. **The game** is in [`lander.rs`](lander.rs). NEAT-AI plays anything that is an `Environment`,
   which can start an episode, and take a step with what a network said.
2. **Look around.** Make a thousand networks with six inputs, two outputs, no hidden neurons and
   random weights between -4 and 4. Let each of them fly the same ten times, and keep the best
   sixty.
3. **Evolve** twice, with everything the same but the beginning. In every generation each of the 60
   networks flies twenty times. A landing has no error. A crash has an error between 0.1 and 1: how
   far from the pad it was, how fast, and how crooked. Evolution stops when the best network lands
   every time, or after sixty generations.
4. **Check** both champions with a thousand flights that they have not flown before.
5. **Draw** how the networks got better, and a film of the better champion.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example lunar_lander
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes a few seconds.

## What you will see

```text
🚀 Lunar Lander: where to start from

Started from              Generations   Lands on the pad in 1000 new flights
one random network                 60         0
the best 60 of 1000                15       988

Both champions, a chart and a film are in .lunar-lander.
```

The better champion landed twenty times of twenty while it learned, and 988 times of a thousand in
flights that it had not seen. In other runs that gap is wider, down to 800 landings. The best
network of a generation is always a little lucky too, so check it with flights that it was not
chosen by.

On the same computer the runs are always the same. Another kind of processor rounds some numbers
differently, and can take evolution another way.

## The files

Everything is in `.lunar-lander`, which git ignores:

- `one.json` and `sixty.json`: the networks.
- `progress.svg` and `film.svg`: the pictures. The film shows the first of the thousand new flights.

## Things to try

These are in [`lunar_lander.rs`](lunar_lander.rs) and [`lander.rs`](lander.rs):

- Set `TRIED` to 100 or to 10,000. When is looking longer worth more than evolving longer?
- Set `"episodesPerCreature"` to 100. Does the champion now land as often in new flights as in those
  it learned with?
- Make the pad half as wide.
- Let the big engine burn for ten seconds in all, and show the network how much is left. The
  champions of eight runs burned it for 12 to 17 seconds.
