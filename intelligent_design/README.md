# 🧬 Intelligent Design: evolve a network, then look for better squashes

A **squash** (also called an activation function) is the function that a neuron puts its sum through
before it passes the result on. TANH, GELU and LOGISTIC are squashes. NEAT-AI has dozens, and which
one a neuron has makes a difference to how well a network can fit its data.

Evolution changes squashes too, but by chance. **Intelligent design** does it on purpose: it takes a
finished network, tries another squash on one hidden neuron after the other, and keeps what raises
the score.

If you have not run any example yet, start with [Getting Started](../getting_started/README.md).

## What happens

1. **Make the data.** A network made by hand, the _teacher_, answers 500 random questions. It has
   four inputs, five hidden neurons with five different squashes, and one output. Evolution sees the
   questions and the answers, never the teacher.
2. **Evolve.** `Creature::new(4, 1, …)` starts with no hidden neurons. `evolve` runs until the mean
   squared error is at most 0.0001, or until one minute has passed.
3. **Scan.** `Scan` goes through the champion's hidden neurons in a random order and gives each the
   squash that you name, which is GELU unless you say otherwise. It scores every changed network on
   all the data. Where the change helps, it tries eight common squashes on that neuron too, and
   keeps the best. It stops when five neurons have improved.
4. **Combine.** Changes that help one at a time may not help together, so `combine` makes one
   network with all of them and scores it. If that is no better than the best single change, the
   best single change stands.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example intelligent_design
```

The first time, Cargo downloads and builds NEAT-AI, which takes a few minutes. After that a run
takes a few seconds. To try another squash, name it:

```bash
cargo run --release --example intelligent_design -- Swish
cargo run --release --example intelligent_design -- LeakyReLU
```

## What you will see

```text
🧬 Intelligent design: evolve a network, then try GELU in it

The champion
  Generations:    99
  Hidden neurons: 11
  Their squashes: ISRU, SOFTSIGN, GELU, GELU, ELU, SELU, Cosine, TANH, LOGISTIC, HARD_TANH, Cube

The scan tried 28 changes.
  Neuron 49d77a9e: ISRU → Swish, score 0.999907420
  Neuron 149e94f8: SELU → LeakyReLU, score 0.999910318
  Neuron 3f1c45b1: ELU → Swish, score 0.999911462

All together: Combined 3 neurons, score: 0.999914 improved by 0.00000675
Squashes now: Swish, SOFTSIGN, GELU, GELU, Swish, LeakyReLU, Cosine, TANH, LOGISTIC, HARD_TANH, Cube

Score before: 0.999906936
Score after:  0.999913688
Error before: 0.000091598
Error after:  0.000084846

The champion, the improved network and a chart are in
.intelligent-design.
```

Read it like this:

- Evolution grew 11 hidden neurons, more than twice as many as the teacher has, and gave them
  squashes of its own choice. It found another way to the same answers.
- Each line of the scan is one neuron that does better on its own: the start of its name, the squash
  it had, the squash that suits it best, and the score of the network with only that changed. None
  of the three ended with GELU. GELU was better than what they had, and then another of the eight
  was better still.
- The score is 1 minus the error, minus a very small amount for every neuron and synapse. So it can
  only rise a little here, because there is only 0.00009 of error left to take away. The two error
  lines show that the scan took away about 7% of it, without adding a neuron or a synapse.

On the same computer every run gives the same networks, though the names of the neurons are new each
time. Another kind of processor rounds some numbers differently, and can take evolution another way.

The run is summed up in a chart, `.intelligent-design/evolution_summary.svg`. This is the one from
the run above:

![What evolution started with and what it came to](../docs/screenshots/intelligent_design/evolution_summary.svg)

The chart counts inputs and outputs as neurons, and shows numbers to three decimals, so an error of
0.00009 reads as 0.

## The files

Everything is in `.intelligent-design`, which git ignores:

- `data/training.bin`: the questions and answers, in the
  [binary format](../docs/binary_training_stream.md) that every NEAT-AI tool reads.
- `champion.json`: the network that evolution found.
- `output/`: one network for each neuron that did better, with only that neuron changed.
- `improved.json`: the network with the changes combined.
- `evolution_summary.svg`: the chart.

## In a real project

Evolution can go on from the improved network: give `improved.json` to `evolve` as the first
creature. And what a scan learns about a network can be kept and used again. NEAT-AI calls that
_tacit knowledge_: a list of which squash suits which neuron, so that a later run can apply it
without a new scan. Several computers can share one list.

## Things to try

- Change `seed` in `OPTIONS` (in [`intelligent_design.rs`](intelligent_design.rs)) for another
  champion. With some seeds the scan finds nothing to improve, and with a few, evolution needs most
  of its minute.
- Raise `targetError` to stop evolution earlier. Does the scan find more to improve in a rougher
  champion?
- Raise `costOfGrowth` to 0.0000001, NEAT-AI's usual value. Evolution then prefers the smaller of
  two networks that are equally good.
