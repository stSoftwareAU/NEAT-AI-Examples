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
don't need any of that to start: `evolveDataSet` (or `evolveDir`, for data stored on disk) runs the
whole loop for you.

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

[`hello_neat.ts`](hello_neat.ts) is about 200 lines, most of them comments. It:

1. writes the four rows above as training examples;
2. creates `new Creature(2, 1)`: two inputs, one output, random weights, no hidden neurons;
3. calls `creature.evolveDataSet(examples, options)` until the error is small or the time runs out;
4. asks the champion for its answer to each row with `creature.activate(...)`;
5. saves the champion with `exportJSON()` and loads it back with `Creature.fromJSON(...)`.

## 🚀 Run it

You need [Deno](https://deno.land/) 2.x, [Rust](https://rustup.rs/), and clones of
[NEAT-AI](https://github.com/stSoftwareAU/NEAT-AI) and
[NEAT-AI-Backpropagation](https://github.com/stSoftwareAU/NEAT-AI-Backpropagation) next to this
repository; [👋 Start here](../README.md#-start-here) gives the exact commands. Then, from this
repository's root folder, run:

```bash
./getting_started/run.sh
```

The first run downloads NEAT-AI from [JSR](https://jsr.io/@stsoftware/neat-ai), so it takes a little
longer; after that a run usually takes between a few seconds and half a minute.

The first lines are set-up messages: the runner checks that NEAT-AI's two Rust libraries (its own
and the training one) are installed (and builds them the first time), and Deno reports what it
downloads. NEAT-AI may also print a line or two of its own while it works. The program's summary
comes at the end, and looks like this real run:

```text
Generations run:  156
Final error:      0.0070 (0 is perfect)
Network size:     3 neurons / 2 synapses at the start → 4 neurons / 5 synapses now

What the champion answers:
  0 XOR 0 = 0   network says -0.043 → 0
  0 XOR 1 = 1   network says 0.929 → 1
  1 XOR 0 = 1   network says 0.856 → 1
  1 XOR 1 = 0   network says 0.017 → 0

4 of 4 answers correct.

Saved the champion to .getting-started/champion.json.
Reloaded copy gives the same answer for 0 XOR 1: 0.929
```

Your numbers will differ. Evolution is random, and although the example sets a seed, NEAT-AI also
does work in parallel, so no two runs are quite the same. The neuron count includes the two input
neurons and the output neuron, so "4 neurons" means evolution grew one hidden neuron. The answers
are rounded to the nearest whole number to decide whether they are right, which is why `-0.043`
counts as 0.

The champion is saved to `.getting-started/champion.json`; open it to see the neurons, synapses,
weights and biases as plain JSON. Occasionally a run stops before every answer is right; the program
says so, and running it again (or raising `maxGenerations`) usually fixes it.

## 🔧 Things to try

- Change `targetError` in `DEFAULT_HELLO_OPTIONS` to `0.001` and see how much longer it takes.
- Drop `populationSize` from 100 to 20. Each generation is quicker, but runs get stuck more often,
  because a small population explores fewer ideas at once.
- Replace XOR with AND (`[1, 1] → 1`, everything else `→ 0`). AND needs no hidden neurons, so the
  network should stay small.
- Add a third input and make the target "exactly one of the three inputs is 1".

## 🧭 Where to go next

The other examples each add one idea. A good order:

1. [🧠 XOR Classification](../xor_classification/README.md): the same problem, with data written to
   disk for `evolveDir`, saved progress between runs, and charts of the error and network size.
2. [🎢 Cart-Pole](../cart_pole/README.md): learning by playing. There is no table of right answers;
   the network controls a cart and is scored on how long it keeps a pole upright (`evolveRL`).
3. [📈 Stock Market](../stock_market/README.md) and [🔢 MNIST](../mnist_classification/README.md):
   bigger supervised problems, with gradient training (backpropagation) mixed into evolution.
4. The technique examples, such as [🔀 Crossover](../crossover/README.md),
   [✂️ Neuron Pruning](../neuron_pruning/README.md) and [🔍 Discovery](../discovery/README.md), each
   isolate one tool from the NEAT-AI family.

The [main README](../README.md) lists every example and the repositories that make up the NEAT-AI
family.
