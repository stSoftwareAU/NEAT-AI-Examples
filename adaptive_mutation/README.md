# 🧬 Adaptive mutation: a large network changes in other ways than a small one

Evolution changes networks at random: another weight, one more neuron, one synapse less. Which kind
of change helps depends on the size of the network. A small one has to grow before it can solve
anything. In a large one there are so many weights to get right that one more neuron hardly ever
helps, and makes every answer slower.

So NEAT-AI looks at the size of a network before it decides how to change it. This example measures
that rule, and then shows what happens when it starts too early.

If you have not run any example yet, start with [Getting Started](../getting_started/README.md).

## What happens

1. **Ask** NEAT-AI 100,000 times what it would change, for networks of nine sizes. Nothing is
   evolved yet.
2. **Write the data.** The task is _parity_: is the number of ones among four bits even? There are
   only sixteen questions, and all of them are in the data. It is hard for its size, because every
   single bit turns the answer around.
3. **Evolve** for it with three settings of the rule, five times each, always for 300 generations.
   Training is off here, so that only evolution is at work and every run can be repeated exactly.
4. **Solve** it with NEAT-AI's own setting, and with training. A run that is stuck after 700
   generations starts again from another first network.

## The rule

The option `adaptiveMutationThresholds` has two sizes, `medium` and `large`. They are numbers of
neurons, and the inputs and outputs count too.

- **Below `medium`** (100), most changes are to a weight or a bias, and the others are of every
  kind.
- **From `medium` to `large`**, weights and biases get a larger share the larger the network is.
- **From `large`** (300), nothing is added any more. The few changes that are not to a weight or a
  bias take something away, or put another squash or another order in its place.

You set it with the other options of a run:

```json
{ "adaptiveMutationThresholds": { "medium": 100, "large": 300 } }
```

NEAT-AI's page about
[adaptive mutation](https://github.com/stSoftwareAU/NEAT-AI/blob/Develop/docs/config/MUTATION_ADAPTATION.md)
has the details.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example adaptive_mutation
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes one to two minutes.

## What you will see

```text
🧬 Adaptive mutation: a large network changes in other ways

Of 100 changes to a network:
  Neurons   Weights and biases   Something new   The rest
       10                 81.1             6.3       12.6
       50                 81.2             6.2       12.6
       99                 81.2             6.3       12.5
      150                 84.1             5.4       10.5
      200                 86.8             4.3        8.8
      250                 89.6             3.4        6.9
      299                 92.4             2.5        5.0
      300                 93.2             0.0        6.8
     1000                 93.3             0.0        6.7

5 runs of 300 generations with each setting:
  Setting                      Neurons at the end   Error
  NEAT-AI's own: 100 and 300                 16.4   0.047
  earlier: 6 and 12                          12.1   0.071
  from the start: 1 and 2                     8.6   0.101

Solving it with NEAT-AI's own setting:
  Try 1:     error 0.0000 after 377 generations
  Right:     16 of 16
  Champion:  14 neurons, 39 synapses

The network and the chart are in .adaptive-mutation.
```

Read it like this:

- Up to 99 neurons the size makes no difference. From there to 300 the share of weights and biases
  rises from 81 to 93 of 100, and that of new neurons and synapses falls. At 300 it is 0.
- The networks for parity are far smaller than 100 neurons, so NEAT-AI's own setting lets them grow.
  With the two other settings they stop growing sooner, and the error stays larger. A network that
  is too small for its task does not get better with better weights alone.
- The error is the mean squared error. In step 3 it is the average of five runs.
- The last step trains some of the networks as well, and that never goes the same way twice. About
  one run in three gets stuck with one answer of the sixteen wrong. A fresh start helps more than
  patience then.

The chart shows how large the networks were on average after each generation of step 3:

![The networks grow for as long as the rule lets them: the earlier it starts, the sooner they stop](../docs/screenshots/adaptive_mutation.svg)

## When to change it

Rarely: NEAT-AI's own setting only matters for networks with more than a hundred neurons.

- **Raise both sizes** when your networks are larger than 300 neurons, and their error no longer
  falls. They may need to grow further.
- **Lower them** when your networks grow and grow, and the error does not get smaller. The option
  `costOfGrowth` is the other way to keep them small: it makes each neuron and synapse cost a little
  of the score. It is 0 in this example, so that only the rule is at work.

## The files

Everything is in `.adaptive-mutation`, which git ignores:

- `champion.json`: the network that solved it.
- `sizes.svg`: the chart.
- `data/parity.bin`: the sixteen questions and their answers, in the
  [binary format](../docs/binary_training_stream.md) that every NEAT-AI tool reads.

## Things to try

These are in [`adaptive_mutation.rs`](adaptive_mutation.rs):

- Set `iterations` in `COMPARING` to 1000. Do the smaller networks catch up?
- Set `costOfGrowth` in `COMPARING` to 0.0001. Which lines of the chart change?
- Remove `"trainPerGen": 0` from `COMPARING`. Does training make up for a network that is small?
