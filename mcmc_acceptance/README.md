# 🌡️ MCMC acceptance: when to keep a change for the worse

A search that only ever takes steps up gets stuck on the first hill it finds. A search that takes
every step only wanders. The **Metropolis-Hastings rule** is the middle way. It is the heart of a
family of methods called MCMC, short for Markov chain Monte Carlo, and NEAT-AI has an option that
uses it.

This example shows the rule by itself first, and then in a real run of NEAT-AI.

If you have not run any example yet, start with [Getting Started](../getting_started/README.md).

## The rule

For every step that the search could take:

- If the step leads up, take it.
- If it leads down by `d`, take it with a chance of `exp(-d / T)`. A long way down is taken less
  often than a short one.

`T` is the **temperature**, and says how daring the search is. When it is high, almost every step is
taken. When it is close to zero, only steps up are.

## What happens

1. **Walk** over a hill in ten dimensions, whose top is at zero. All of it is written out in the
   example, in about 30 lines. What is the right temperature? For a walk like this one it is known
   to be the one at which 23.4% of all steps are taken (Roberts, Gelman and Gilks, 1997, _Annals of
   Applied Probability_). With more, the steps are too timid. With fewer, the walk mostly stands
   still.

   So the walk finds its own temperature. After a step that it took, it gets a little cooler, and
   after one that it didn't take, a little warmer. The two balance when it takes 23.4%.
2. **Make the data.** A network made by hand, the _teacher_, answers 256 random questions.
3. **Evolve** a network for the same data, from three inputs and an output with nothing between
   them, with the option `mcmc` turned on. It stops when the mean squared error is at most 0.02, or
   after five minutes.
4. **Save** the champion and two charts.

```mermaid
flowchart LR
    P["🎲 Try a step"] --> Q{"Up?"}
    Q -- yes --> T["✅ Take it<br/>and cool down a little"]
    Q -- no --> C{"Lucky?<br/>exp(-d / T)"}
    C -- yes --> T
    C -- no --> S["⛔ Stay<br/>and warm up a little"]
    T --> P
    S --> P
```

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example mcmc_acceptance
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes a few seconds.

## What you will see

```text
🌡️ MCMC acceptance: when to keep a change for the worse

Walking over a hill...
  Steps    1 to  200: it took  6.0% of them
  Steps  201 to 1000: it took 16.2% of them
  Steps 2001 to 4000: it took 23.2% of them

Evolving a network...
  Generations:  287
  Error:        0.0199
  Changes of weights and biases that it kept
    In the first 50 generations: 98%
    In the last 50 generations:  66%

The network and the charts are in .mcmc-acceptance.
```

The walk starts much too cold, and hardly moves. It warms up, and from then on it takes close to
23.4% of its steps. This is its chart, `.mcmc-acceptance/walk.svg`. Blue is the share of the latest
200 steps that it took, and orange is the temperature:

![The share of steps taken rises to 23.4% and stays around it, while the temperature rises and levels off](../docs/screenshots/mcmc_acceptance.svg)

In the evolution NEAT-AI becomes more choosy as it cools. It starts by keeping nearly every change,
and ends by keeping two in three.

## What the option does in NEAT-AI, and what it doesn't

`mcmc` is off unless you turn it on. Then the rule decides about each mutation that changes only
weights and biases. Two things are different from the walk:

- **It looks at the size of the numbers, not at the error.** A network's score goes down a little
  when it has large weights and biases, because those make it touchy. Only numbers above 1 cost
  something. When a change makes that cost lower, or leaves it the same, it is kept. When the cost
  rises, the rule decides. Whether the change makes better answers is seen later, when the network
  is scored like all others.
- **It doesn't get down to 23.4%.** NEAT-AI aims for that share too, but about half of all changes
  cost nothing, and those are always kept. With the seeds 1 to 8 the last generations kept between
  66% and 92%.

Changes of the structure, such as a new neuron, aren't put to the rule.

The costs are small. At the temperatures that NEAT-AI starts with, from 1.0 down to 0.01, it keeps
almost everything, so this example starts at 0.05 and may go down to 0.00001.

**Don't expect too much of it.** With the seeds 1 to 8 this problem took between 90 and 853
generations with the option, and between 39 and 795 without it. Six of the eight were quicker
without it, and the weights didn't come out smaller with it. Measure it on your own problem before
you rely on it.

The run is summed up in a chart, `.mcmc-acceptance/evolution_summary.svg`. This is the one from the
run above:

![What evolution started with and what it came to](../docs/screenshots/mcmc_acceptance/evolution_summary.svg)

On the same computer every run gives the same network. Another kind of processor rounds some numbers
differently, and can take evolution another way.

## The files

Everything is in `.mcmc-acceptance`, which git ignores:

- `walk.svg`: the chart of the walk.
- `data/training.bin`: the questions and answers, in the
  [binary format](../docs/binary_training_stream.md) that every NEAT-AI tool reads.
- `champion.json`: the network that evolution found.
- `evolution_summary.svg`: the chart of the evolution.

The example is in two files. [`mcmc_acceptance.rs`](mcmc_acceptance.rs) is the program, and
[`chart.rs`](chart.rs) draws the walk.

## Things to try

- Start the walk at a temperature of 100 in place of 0.01. Does it still find 23.4%?
- Make the steps of the walk shorter: change the 0.5 in `walk` to 0.1. The share is the same in the
  end, but what has happened to the temperature?
- Turn `mcmc` off in `OPTIONS`. How many generations does it take then, and with other seeds?
- Set `initialTemperature` to 1, as NEAT-AI does by itself. How many changes does it keep now?
- After this, run [Crossover](../crossover/README.md), the other way in which NEAT-AI makes new
  networks.
