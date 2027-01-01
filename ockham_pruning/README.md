# ✂️ Ockham Pruning: trim an evolved network with NEAT-AI-Ockham

Evolution is good at finding a network that works, but it rarely finds the _smallest_ one. Along the
way it adds synapses (connections) and neurons that helped once and no longer do. They cost time
every time the network runs, and they make the network harder to understand.

[NEAT-AI-Ockham](https://github.com/stSoftwareAU/NEAT-AI-Ockham) is a tool in the NEAT-AI family
that cleans this up. Its name comes from **Ockham's razor**: when two explanations fit equally well,
prefer the simpler one. This example evolves a network with NEAT-AI and then hands the champion to
Ockham.

If you have not run any example yet, start with [Getting Started](../getting_started/README.md).

## What happens

1. **Make the data.** The task is _4-bit even parity_: four inputs that are each 0 or 1, and the
   answer is 1 when an even number of them are 1. There are only 16 possible inputs, so the training
   file holds all of them. It is written as `training.bin`, a plain list of 32-bit numbers (four
   inputs, then the answer, for each record). Every NEAT-AI tool reads this format.
2. **Evolve.** `Creature::new(4, 1, …)` starts with no hidden neurons. Parity, like XOR, cannot be
   solved without them, so evolution has to grow some. `evolve` runs until the error is below 0.03,
   or the generations or the time run out.
3. **Save.** The champion is written to `.ockham-pruning/champion.json` with `to_json()`.
4. **Prune.** `establish_run`, from Ockham's library, gets the champion, the training folder and a
   time limit of 60 seconds. Ockham tries removing synapses and neurons, one candidate at a time and
   in bundles, and keeps a removal only when the score goes **up**. It never changes the file it was
   given.

   Ockham leaves the scoring to whoever calls it. Here that is `Scorer`, a few lines in the example:
   the score is 1 minus the mean squared error over the whole training set, minus a very small
   amount for every neuron and synapse. So higher is better, and of two networks that are equally
   good the smaller one wins.
5. **Compare.** The example loads the pruned network from `best.json` and asks both networks for
   their answer to every case.

## Run it

You need [Rust](https://rustup.rs/) and a clone of this repository, nothing else. From the
repository's root folder, run:

```bash
cargo run --release --example ockham_pruning
```

The first time, Cargo downloads and builds NEAT-AI and Ockham, which takes a few minutes. After that
a run takes a few seconds.

## What you will see

Ockham logs what it tries, in lines that start with `●`. The example's own lines look like this:

```text
Before Ockham: 13 hidden neurons, 45 synapses, error 0.0005, 16 of 16 cases right
After Ockham:  5 hidden neurons, 19 synapses, error 0.0003, 16 of 16 cases right
Changes kept:  2 (one change can remove many parts)
Ockham stopped because: scan-complete

The champion, the pruned network and Ockham's journal are in
.ockham-pruning.
```

Read it like this:

- Ockham removed 8 of the 13 hidden neurons and 26 of the 45 synapses, and the network still gets
  all 16 cases right.
- The error went down as well. Ockham does not ask for that, only for a better score, but parts that
  do no good often do a little harm.
- `scan-complete` means Ockham tried every candidate it found before the 60 seconds were over.

On the same computer every run gives the same networks. Another kind of processor rounds some
numbers differently, and can take evolution another way.

To see what Ockham tried, rather than only what it kept, look at its journal,
`.ockham-pruning/ockham/experiments.jsonl`. It has one JSON record per line, with a `start` record
before the first change and a `stop` record at the end.

## How this differs from the Neuron Pruning example

[✂️ Neuron Pruning](../neuron_pruning/README.md) applies one fixed rule: it removes hidden neurons
whose output never changes and folds their effect into the neurons they feed. Ockham can remove
synapses as well as neurons, and it decides by measuring the score on the training data rather than
by a rule.

## Things to try

- Change `seed` in `OPTIONS` (in [`ockham_pruning.rs`](ockham_pruning.rs)) and compare how much
  different champions can be trimmed. With some seeds evolution gets stuck before it solves parity,
  and with others Ockham keeps nothing because every part earns its place.
- Raise `targetError` to stop evolution earlier. A rougher champion usually leaves Ockham more to
  remove.
- Open `champion.json` and `best.json` side by side to see which synapses went.
