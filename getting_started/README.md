# 👋 Getting Started — your first NEAT-AI program

This is the place to start if you are new to NEAT-AI, to neural networks, or to both. It explains
the handful of ideas you need, runs the smallest complete program, and then points you at the other
examples in a sensible order.

## 🧩 The ideas in five minutes

A **neural network** is a function built from small pieces. Numbers go in at the **input neurons**,
flow along **synapses** (weighted connections) through any **hidden neurons**, and come out at the
**output neurons**. Each neuron adds up what reaches it, adds its own **bias**, and passes the total
through an **activation function** (NEAT-AI calls it a **squash**) such as a sigmoid curve. The
weights and biases decide what the network computes.

Most libraries fix the network's shape (how many neurons, which connections) by hand and only learn
the weights. **NEAT** (NeuroEvolution of Augmenting Topologies, Stanley & Miikkulainen 2002) also
learns the shape. It works like breeding:

1. Start with a **population** of small, random networks.
2. Measure how good each one is. The **error** is how far its answers are from the right answers;
   the **score** (or **fitness**) is the same thing turned round, so higher is better.
3. Keep the best, and make new networks from them by **mutation** (nudge a weight, add a neuron, add
   a synapse, remove one) and **crossover** (combine two parents).
4. Repeat. Each round is a **generation**. The best network so far is the **champion**.

NEAT-AI calls each network a **creature**. On top of plain NEAT it adds gradient training
(backpropagation, written in Rust), targeted structural changes (Discovery), pruning, and more. You
don't need any of that to start: one call, `evolve`, runs the whole loop for you.

## 🧠 The example: learn XOR

XOR ("exclusive or") takes two inputs that are each 0 or 1 and answers 1 when exactly one of them is
1:

| a | b | a XOR b |
| - | - | ------- |
| 0 | 0 | 0       |
| 0 | 1 | 1       |
| 1 | 0 | 1       |
| 1 | 1 | 0       |

No straight line separates the 1s from the 0s, so a single neuron with the usual S-shaped squash
cannot draw that pattern. Evolution has to find another shape: usually it grows one or more hidden
neurons, and sometimes it gives a neuron a bump-shaped squash instead. That makes XOR the
traditional first test of any NEAT implementation.

[`hello_neat.rs`](hello_neat.rs) is a short Rust program, and much of it is comments. It:

1. writes the four rows above as records: inputs, and the right answer;
2. makes a first network with `Creature::new(2, 1, …)`: two inputs, one output, random weights, no
   hidden neurons;
3. calls `evolve(…)`, which runs until the error is small or the time is up, and gives back the
   champion;
4. asks the champion for its answer to each row with `champion.activate(…)`;
5. saves the champion with `to_json()` and loads it again with `Creature::from_json(…)`.

## 🚀 Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example getting_started
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes a few seconds. It looks like this:

```text
Generations:  66
Error:        0.0199 (0 is perfect)
At the start: 0 hidden neurons, 2 synapses
Now:          2 hidden neurons, 9 synapses

What the champion answers:
  0 XOR 0 = 0   it says 0.153 → 0
  0 XOR 1 = 1   it says 0.802 → 1
  1 XOR 0 = 1   it says 0.871 → 1
  1 XOR 1 = 0   it says -0.010 → 0

4 of 4 answers are right.

The champion is saved in .getting-started/champion.json.
Loaded again, it says 0.802 to 0 XOR 1.
```

Your numbers will differ. Evolution is random, and although the example sets a seed, NEAT-AI also
does work in parallel, so no two runs are quite the same. The answers are rounded to 0 or 1 to
decide whether they are right.

The champion is saved to `.getting-started/champion.json`. Open it to see the neurons, synapses,
weights and biases as plain JSON. If a run ever stops before every answer is right, the program says
so.

## 🔧 Things to try

- Change `targetError` in `OPTIONS` to `0.001` and see how much longer it takes.
- Drop `populationSize` from 100 to 20. Each generation is quicker, but runs get stuck more often,
  because a small population explores fewer ideas at once.
- Replace XOR with AND (`1, 1 → 1`, everything else `→ 0`). AND needs no hidden neurons, so the
  network should stay small.
- Add a third input and make the target "exactly one of the three inputs is 1".

## 🧭 Where to go next

The other examples each add one idea. Most are still in TypeScript, and
[👋 Start here](../README.md#-start-here) says what they need. A good order:

1. [🧠 XOR Classification](../xor_classification/README.md): the same problem, with its data in a
   file, and runs that each carry on where the last one stopped.
2. [🎢 Cart-Pole](../cart_pole/README.md): learning by playing. There is no table of right answers;
   the network controls a cart and is scored on how long it keeps a pole upright.
3. [📈 Stock Market](../stock_market/README.md): how to find out whether a good result means
   anything.
4. [🔢 MNIST](../mnist_classification/README.md): a bigger supervised problem, with gradient
   training (backpropagation) mixed into evolution.
5. The technique examples, such as [🔀 Crossover](../crossover/README.md),
   [✂️ Neuron Pruning](../neuron_pruning/README.md) and [🔍 Discovery](../discovery/README.md), each
   isolate one tool from the NEAT-AI family.

The [main README](../README.md) lists every example and the repositories that make up the NEAT-AI
family.
