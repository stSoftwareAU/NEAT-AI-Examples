# 🧠 Memetic evolution: remember what made a network better

Evolution changes a network at random and keeps what helps. Most changes don't help. But one that
did says something: more of the same may help again.

A _meme_ is what you learn from others in your own lifetime, in place of your genes. So a search
that also learns in this way is called **memetic** (Moscato, 1989). NEAT-AI's evolution is one. This
example shows the idea by itself first, and then in a real run.

If you have not run any example yet, start with [Getting Started](../getting_started/README.md).

## What happens

1. **Make the data.** A network made by hand, the _teacher_, answers 256 random questions. It has
   two inputs, two hidden neurons and an output: six weights and three biases.
2. **Search with and without a memory.** Two searches look for those nine numbers. Both start with
   the same random ones. Each time they make ten new networks from the best one so far, and keep the
   best of them if it is better. They stop when the mean squared error is at most 0.001.
   - One search changes all nine numbers a little, at random.
   - The other one does the same for five of the ten. For the other five it remembers what its best
     network was before the last change that helped, and goes further the same way. It does that
     with NEAT-AI's own fine-tuning.

   Luck decides a single search, so there are 20 of each.
3. **Evolve** a network for the same data with NEAT-AI, and count how each better network came
   about.
4. **Save** the champion and two charts.

```mermaid
flowchart LR
    B["🏆 Best network"] --> R["🎲 Five random<br/>changes"]
    B --> M["🧠 Five steps further<br/>the way that helped"]
    R --> Q{"Is one<br/>better?"}
    M --> Q
    Q -- "yes: remember<br/>the old one" --> B
    Q -- no --> B
```

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example memetic_evolution
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes a few seconds.

## What you will see

```text
🧠 Memetic evolution: remember what made a network better

Searching for the teacher's numbers, 20 times each way...
  Without a memory: 326 networks on average
  With a memory:    221
  The memory was quicker 17 times

Evolving a network...
  Generations:  40
  Error:        0.0009
  What made the best network better
    The memory: 15 times
    Training:   5 times

The network and the charts are in .memetic-evolution.
```

The search with a memory needs about a third fewer networks. This is the chart of the first two
searches, `.memetic-evolution/search.svg`. The scale is logarithmic, so the steps near the bottom
are much smaller than they look:

![The error falls faster in the search with a memory, and reaches 0.001 after fewer networks](../docs/screenshots/memetic_evolution.svg)

The memory is no magic. In 100 searches of each kind it was quicker 85 times, and needed 242
networks on average where the other one needed 318. But it can lead the wrong way too. Its slowest
search took 1,381 networks, and the slowest without it took 431. That is why half of the new
networks stay random.

The searches are the same on every computer of the same kind. The evolution isn't, because how much
it trains depends on how fast your computer is. It took between 23 and 46 generations in most of our
runs.

## What NEAT-AI does with it

In NEAT-AI this is always on. A network whose weights and biases were changed carries a note of what
they were before, and what its score was. In each generation NEAT-AI puts the champion beside the
one before it, beside what its own note says and beside others that are like it. From each
difference it makes new networks that go further the same way.

The option `fineTunePopulation` says how many. It starts with a fifth of the population, and moves
between 10% and 40% by how often that helped.

NEAT-AI has a second way to learn inside a generation: **training**, which works out from the errors
which way each weight should go. The program counts both. What is left, when the champion came from
neither, is a lucky mutation or a good child of two parents.

On a problem as small as this one you don't have to care. With all three numbers of
`fineTunePopulation` at 0, which leaves very little of it, 16 runs took about as long as with the
usual ones.

The run is summed up in a chart, `.memetic-evolution/evolution_summary.svg`. This is the one from
the run above:

![What evolution started with and what it came to](../docs/screenshots/memetic_evolution/evolution_summary.svg)

## The files

Everything is in `.memetic-evolution`, which git ignores:

- `search.svg`: the chart of the two searches.
- `data/training.bin`: the questions and answers, in the
  [binary format](../docs/binary_training_stream.md) that every NEAT-AI tool reads.
- `champion.json`: the network that evolution found.
- `evolution_summary.svg`: the chart of the evolution.

The program is [`memetic_evolution.rs`](memetic_evolution.rs).

## Things to try

- Set `FROM_MEMORY` to 10, so that no change is random. What happens to a search that remembers only
  one way?
- Set `GOAL` to 0.0001. Is the memory still a help so close to the end?
- Make the random changes larger: put 1.0 in place of 0.3 in `changed`.
- After this, run [Crossover](../crossover/README.md), where a network learns from two parents.
