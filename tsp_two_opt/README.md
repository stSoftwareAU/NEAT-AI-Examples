# 🧭 TSP 2-Opt: when to take a step back

A search for a short tour tries one change after another, and keeps the ones that help. Soon no
change helps any more, and it is stuck. Here a network learns when to accept a change that makes
things worse, because something better comes after it:

![Two searches start from the same tour through 50 cities. The one that only keeps shorter tours is soon stuck. In the other one the length goes up and down, and is shorter in the end](../docs/screenshots/tsp_two_opt.svg)

The problem is the one of the travelling salesperson, TSP for short: get to every city once and home
again, on a short tour. [TSP Constructive](../tsp_constructive/README.md) plans a tour from nothing.
This example takes a whole tour, and makes it shorter.

## Stuck on a hill

The search starts with the tour that always goes to the nearest city. Then it tries swaps that come
up by chance. A swap takes two roads out of the tour, and puts it together again with two others.
People call that 2-opt.

Keep a swap if the tour got shorter, and undo it if not: that looks like the right rule. But it is
like walking through hills in the fog, always down. It ends in the first hollow, and the deep valley
is behind the next hill. Somebody who wants to get there has to go up first.

Always going up is no better, because that leads nowhere. So how far up, and when? That is what the
network decides. It sees two numbers about a swap that makes the tour longer, and says yes or no:

| Input | What it is                                                              |
| ----- | ----------------------------------------------------------------------- |
| 0     | how much longer the tour gets, in strides                               |
| 1     | which part of the search is still to come: 1 at the start, 0 at the end |

A stride is about how far it is from a city to its neighbours, so that a map in kilometres looks
like a small one without a unit. A swap that makes the tour shorter is always made, without asking
the network. What counts in the end is the shortest tour on the way, so a step back can never do
harm in the end. It only costs time.

This is not only about tours. Timetables, factory plans and the layout of a chip are made better one
change at a time too, and get stuck in the same way.

## What happens

1. **The game** is in [`search.rs`](search.rs). NEAT-AI plays anything that is an `Environment`,
   which can start an episode, and take a step with what a network said.
   [Cart-Pole](../cart_pole/README.md) explains that, and is the easiest one to start with. Here an
   episode is a search on a map, and a step is one decision. The maps are in
   [`common/cities.rs`](../common/cities.rs).
2. **Evolve.** In every generation each of the 60 networks searches on ten random maps with 50
   cities, and tries 3000 swaps on each. The next generation gets other maps. The first network has
   two inputs, one output, no hidden neurons and random weights. Its error is the length of its
   tours, as a share of those at the start. That never gets to 0, so there is no target, and it is
   over after 60 generations.
3. **Check** the champion on 200 new maps, on larger ones with more swaps, and on three real ones.
   They come from TSPLIB, a collection of maps that people have compared their tours on since 1991,
   and their shortest tours are known. One is a circuit board that a machine drills 442 holes in.
4. **Ask** it how big a step back it takes, and when.
5. **Draw** a film of two searches on the same map, with the same start.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example tsp_two_opt
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes a few seconds.

## What you will see

```text
🧭 TSP 2-Opt: when to take a step back

Generation  1: the best tours are 15.4% shorter than at the start
Generation  2: the best tours are 15.4% shorter than at the start
Generation  5: the best tours are 15.4% shorter than at the start
Generation 10: the best tours are 16.8% shorter than at the start
Generation 20: the best tours are 19.1% shorter than at the start
Generation 50: the best tours are 20.2% shorter than at the start
Generation 60: the best tours are 20.2% shorter than at the start

The tours get shorter by     only shorter ones   the network decides
200 new maps,  50 cities                11.7%                 15.4%
 20 new maps, 200 cities                10.8%                 16.9%

They are longer than the shortest one by
Burma, 14 cities                          4.4%                  0.0%
Ulysses, 22 cities                        5.2%                  0.9%
circuit board, 442 holes                 12.2%                  4.0%

How big a step back does it take?
With 100% of the swaps still to come: up to 1.43
With  75% of the swaps still to come: up to 1.11
With  50% of the swaps still to come: up to 0.78
With  25% of the swaps still to come: up to 0.46
With   0% of the swaps still to come: up to 0.13

The champion and a film of two searches are in .tsp-two-opt.
```

The two searches in the check have the same start and the same number of swaps, and differ only in
who decides. On the circuit board the network's tours are 4% longer than the shortest one that
exists, and the others are 12% longer. It never saw a map like that while it learned.

Look at **the step back**. At the start the network accepts a tour that is more than a stride
longer, then it gets stricter and stricter, and at the end it accepts next to nothing. Nobody told
it to. People found the same rule in the 1980s, and call it simulated annealing, after the metal
that gets hard and smooth when it cools down slowly. A close relative without chance, which is what
the network does, is threshold accepting.

The numbers of the generations are about the ten maps of each one. Some tens are easier than others,
and the best result so far stays, so they look better than the check. The check is what counts.

On the same computer the runs are always the same. Another kind of processor rounds some numbers
differently, and can take evolution another way.

## How far does it reach?

24 runs, which differ only in the seed, gave these:

| Maps                     | only shorter ones            | the run in the middle        | the best | the worst |
| ------------------------ | ---------------------------- | ---------------------------- | -------- | --------- |
| 200 new, 50 cities       | 11.7% shorter than the start | 15.0% shorter than the start | 15.4%    | 13.1%     |
| 20 new, 200 cities       | 10.8% shorter than the start | 16.2% shorter than the start | 16.9%    | 13.8%     |
| circuit board, 442 holes | 12.2% above the shortest     | 4.0% above the shortest      | 2.5%     | 8.8%      |

Every one of the 24 networks did better than the search that only keeps shorter tours. In 22 of them
the step back gets smaller and smaller to the end. One accepts the same small step from start to
finish, and one stops early. They are the two that did worst.

We also wrote 30 rules by hand that start with a step of some size and go down to 0 in a straight
line. The best one started at 1.5 strides, and its tours on the 200 maps were 15.3% shorter than at
the start. So evolution found a rule that is as good as one that we had to know about first.

## The files

Everything is in `.tsp-two-opt`, which git ignores:

- `champion.json`: the network.
- `film.svg`: the film.

## Things to try

These are in [`tsp_two_opt.rs`](tsp_two_opt.rs) and [`search.rs`](search.rs):

- Let it try ten times as many swaps. With more time it pays to go slower. Does the same network
  make use of it, or does one that learned with more swaps do better?
- Start from a tour by chance instead of the one that goes to the nearest city.
- Show the network a third number, such as how much longer the tour is than the shortest one so far.
- Start with the tours of [TSP Constructive](../tsp_constructive/README.md). One network plans, and
  the other one improves the plan.
