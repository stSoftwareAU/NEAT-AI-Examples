# 🔍 Discovery: find a network's structure from its answers

How many neurons does a problem need, and what should be connected to what? In most kinds of machine
learning a person decides that before the learning starts. NEAT-AI finds it out.

This example makes a small network, keeps it secret, and shows evolution only its answers. Evolution
starts with no hidden neurons and has to find a structure that gives the same answers.

There are two ways to change a structure:

- **At random.** Textbook NEAT adds a random neuron or a random connection, and keeps it if the
  score goes up. That is what this example shows.
- **Science-driven.** With [NEAT-AI-Discovery](https://github.com/stSoftwareAU/NEAT-AI-Discovery),
  structural mutation is error-driven instead. It records what every neuron does with the training
  data. It finds neurons that are **saturated** (stuck at their limit), **dead** (always 0),
  **bimodal** (they have two separate jobs) or a **bottleneck** (many connections in, few out), and
  **dormant** connections that pass on next to nothing. It compares that with the errors, and
  proposes changes where they should help.

NEAT-AI does both in one evolution where it can. Discovery needs a graphics card, and this example
runs on any computer, so it leaves that out (`"discoverySampleRate": -1`). What you see here is how
far chance gets on its own.

If you have not run any example yet, start with [Getting Started](../getting_started/README.md).

## What happens

1. **Make the data.** A network made by hand, the _teacher_, answers 256 random questions. It has
   four inputs, four hidden neurons and one output. Evolution sees the questions and the answers,
   never the teacher.
2. **Evolve.** `Creature::new(4, 1, …)` has four inputs that go straight to the output, with random
   weights. That is too simple for this data: without hidden neurons the error stays at about
   0.00018. `evolve` runs until the mean squared error is at most 0.00001, or until five minutes
   have passed.
3. **Compare** the structure of the champion with that of the teacher.
4. **Save** both networks and a chart of the run.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example discovery
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes a few seconds.

## What you will see

```text
🔍 Discovery: find a network's structure from its answers

Generations: 849
Error:       0.0000098

The start
  Hidden neurons: none
  Synapses:       4

The champion
  Hidden neurons: SINE, ELU, LeakyReLU, GELU, SQRT, Mish
  Synapses:       41

The teacher
  Hidden neurons: TANH, LeakyReLU, LOGISTIC, SELU
  Synapses:       14

The teacher, the champion and a chart are in .discovery.
```

Read it like this:

- An error of 0.00001 means that the champion's answers are about 0.003 off. All answers are between
  0 and 1.
- The words are **squashes**: the function that a neuron puts its sum through before it passes the
  result on.
- Evolution found a structure that works, and it is not the teacher's. There are many networks that
  give the same answers, and the answers don't say which one made them.
- The champion is larger than it has to be. Evolution stops at the first network that is good
  enough, and doesn't look for the smallest one. [Ockham Pruning](../ockham_pruning/README.md) does.

On the same computer every run gives the same networks. Another kind of processor rounds some
numbers differently, and can take evolution another way.

The run is summed up in a chart, `.discovery/evolution_summary.svg`. This is the one from the run
above:

![What evolution started with and what it came to](../docs/screenshots/discovery/evolution_summary.svg)

## The files

Everything is in `.discovery`, which git ignores:

- `data/training.bin`: the questions and answers, in the
  [binary format](../docs/binary_training_stream.md) that every NEAT-AI tool reads.
- `teacher.json`: the network that made them.
- `champion.json`: the network that evolution found.
- `evolution_summary.svg`: the chart.

## Things to try

All of these are in [`discovery.rs`](discovery.rs):

- Set `costOfGrowth` to 0, so that neurons and synapses cost nothing. How large does the champion
  get?
- Set `costOfGrowth` to 0.0001. Now a neuron costs more than it can gain. What happens to the error?
- Change `seed`. With some seeds the error is down in a few seconds. With others it is still above
  0.00001 after 2,000 generations.
- Set `trainPerGen` to 8, so that eight networks in every generation learn with backpropagation too.
  It often gets there in half the generations, with a smaller champion.
- Give the teacher another hidden neuron. Does evolution need more of them too?
