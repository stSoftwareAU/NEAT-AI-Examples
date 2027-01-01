# 📍 TSP Constructive: one network that judges every city

A salesperson has to get to every city of a map once and home again, on a short tour. Here a network
plans the tour. It learns on small random maps in a few seconds, and then plans tours through places
that it never saw, like these from the travels of Ulysses:

![Two tours through the same 22 places grow from city to city. The one that always goes to the nearest city has to come back for the ones it left out. The network's tour goes round once and is a third shorter](../docs/screenshots/tsp_constructive.svg)

This is the travelling salesperson problem, TSP for short. Nobody knows a quick way to the shortest
tour through many cities, so people look for a quick way to a good one.

## Ask about one city at a time

A network has a fixed number of inputs and outputs, but maps have any number of cities. With an
input and an output for each city, a network would only ever fit maps of one size. It would also
have to learn for the first city all over again what it knows about the second.

So the network here has only one output, and looks at **one city at a time**. It says how good this
city would be as the next one. Every city that is left gets its turn, and the tour goes to the one
with the highest number. Then it starts again from there. The same small network is asked again and
again, so it plans a tour through 12 cities or through 100.

This works wherever a choice is between things of the same kind: moves in a game, orders in a
warehouse, or words that could come next.

The network sees three numbers of a city:

| Input | How far the city is                             |
| ----- | ----------------------------------------------- |
| 0     | from here                                       |
| 1     | from where the tour began                       |
| 2     | from the other cities that are left, on average |

They are all measured in strides. A stride is about how far it is from a city to its neighbours, so
that a map in kilometres with many cities looks like a small one without a unit.

## What happens

1. **The game** is in [`trip.rs`](trip.rs). NEAT-AI plays anything that is an `Environment`, which
   can start an episode, and take a step with what a network said.
   [Cart-Pole](../cart_pole/README.md) explains that, and is the easiest one to start with. Here an
   episode is a tour on a map, and a step is a look at a city. The maps are in
   [`common/cities.rs`](../common/cities.rs).
2. **Evolve.** In every generation each of the 60 networks plans a tour on twenty random maps of 10
   to 16 cities. The next generation gets other maps. The first network has three inputs, one
   output, no hidden neurons and random weights. Its error is the length of its tours, as a share of
   the tours that always go to the nearest city. That never gets to 0, so there is no target, and it
   is over after 200 generations.
3. **Check** the champion on a thousand new maps, on larger ones, and on two real ones. Burma and
   Ulysses come from TSPLIB, a collection of maps that people have compared their tours on since
   1991, and their shortest tours are known.
4. **Ask** it what it goes by.
5. **Draw** a film of two tours.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example tsp_constructive
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes a few seconds.

## What you will see

```text
📍 TSP Constructive: one network that judges every city

Generation   1: the best tours have 1.74 times the length of those to the nearest city
Generation   2: the best tours have 1.60 times the length of those to the nearest city
Generation   5: the best tours have 0.93 times the length of those to the nearest city
Generation  10: the best tours have 0.91 times the length of those to the nearest city
Generation  20: the best tours have 0.90 times the length of those to the nearest city
Generation  50: the best tours have 0.88 times the length of those to the nearest city
Generation 100: the best tours have 0.87 times the length of those to the nearest city
Generation 200: the best tours have 0.86 times the length of those to the nearest city

The tours are longer than the shortest one by
                         always the nearest   the network
1000 new maps, 12 cities              12.5%          3.7%
Burma, 14 cities                      21.8%          7.0%
Ulysses, 22 cities                    50.9%          3.5%
On maps of 30 cities, its tours are 8.8% shorter than those to the nearest.
On maps of 100 cities, its tours are 7.6% shorter than those to the nearest.

What it goes by: it takes a detour of
0.55 for a city that is 1 further from the start, and
0.44 for a city that is 1 further from the others that are left.

The champion and a film of two tours are in .tsp-constructive.
```

Always going to the nearest city is not a bad plan, but it leaves some cities behind, and has to
come back for them in the end. The network's tours are much closer to the shortest ones. It never
saw Burma or Ulysses while it learned.

Look at **what it goes by**. Nobody told it a rule, and it found one that makes sense: take a city
first when it is far from the start, and when it is far from all the others, because it will be out
of the way later. We also wrote 81 rules like that by hand, with other numbers for the two detours.
The best one was just as good, 3.7% above the shortest.

On the same computer the runs are always the same. Another kind of processor rounds some numbers
differently, and can take evolution another way.

## How far does it reach?

24 runs, which differ only in the seed, gave these:

| Maps                | the run in the middle         | the best | the worst |
| ------------------- | ----------------------------- | -------- | --------- |
| 1000 new, 12 cities | 3.7% above the shortest       | 3.6%     | 4.6%      |
| Ulysses, 22 cities  | 7.6% above the shortest       | 3.5%     | 16.0%     |
| 50 new, 30 cities   | 9.6% shorter than the nearest | 10.4%    | 8.1%      |
| 50 new, 100 cities  | 7.4% shorter than the nearest | 8.8%     | 62% more  |

All the networks learned the small maps about equally well, and all were good on maps of 30 cities.
But on 100 cities seven of the 24 planned tours that were longer than those to the nearest city. On
a large map the other cities are further away than any that the networks learned with, and nothing
had told them what to do there. A network that can read a larger problem doesn't always know what to
do with it. Try it before you trust it, and let it learn with what it will meet.

## The files

Everything is in `.tsp-constructive`, which git ignores:

- `champion.json`: the network.
- `film.svg`: the film.

## Things to try

These are in [`tsp_constructive.rs`](tsp_constructive.rs) and [`trip.rs`](trip.rs):

- Plan a tour from every city of a map, and keep the shortest. In our trials that brought the tours
  on 12 cities to within 0.2% of the shortest.
- Let some of the maps in `Maps::Small` have 100 cities, and try a few seeds. Are there still
  networks that get lost on large maps?
- Take away the input with the distance to the other cities. How much does it matter?
- Show the network one more number, such as how far the city is from its nearest neighbour.
