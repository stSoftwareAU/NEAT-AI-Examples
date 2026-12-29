# ✂️ Ockham Pruning: trim an evolved network with NEAT-AI-Ockham

Evolution is good at finding a network that works, but it rarely finds the _smallest_ one. Along the
way it adds synapses (connections) and neurons that helped once and no longer do. They cost time
every time the network runs, and they make the network harder to understand.

[NEAT-AI-Ockham](https://github.com/stSoftwareAU/NEAT-AI-Ockham) is a separate Rust program in the
NEAT-AI family that cleans this up. Its name comes from **Ockham's razor**: when two explanations
fit equally well, prefer the simpler one. This example evolves a network with NEAT-AI and then hands
the champion to Ockham.

If you have not run any example yet, start with [Getting Started](../getting_started/README.md).

## What happens

1. **Make the data.** The task is _4-bit even parity_: four inputs that are each 0 or 1, and the
   answer is 1 when an even number of them are 1. There are only 16 possible inputs, so the training
   file holds all of them. It is written as `training.bin`, a plain list of 32-bit numbers (four
   inputs, then the answer, for each record). Every NEAT-AI tool reads this format.
2. **Evolve.** `new Creature(4, 1)` starts with no hidden neurons. Parity, like XOR, cannot be
   solved without them, so evolution has to grow some. `evolveDir` runs until the error is below
   0.03 or the time limit is reached.
3. **Save.** The champion is written to `.ockham-pruning/champion.json` with `exportJSON()`.
4. **Prune.** The example starts `neat_ai_ockham` with the champion, the training folder and the
   path of `rust_scorer`:

   ```bash
   neat_ai_ockham .ockham-pruning/champion.json .ockham-pruning/data \
     --output-dir .ockham-pruning/ockham --timeout-seconds 60 --scorer rust_scorer
   ```

   Ockham tries removing synapses and neurons, one candidate at a time and in small bundles. It
   scores each candidate on the whole training set with
   [NEAT-AI-scorer](https://github.com/stSoftwareAU/NEAT-AI-scorer) and keeps a removal only when
   the score goes **up**. In this example the score is 1 minus the mean squared error, so higher is
   better. Ockham never changes the file it was given.
5. **Compare.** The example reads Ockham's journal, `experiments.jsonl` (one JSON record per line,
   with a `start` record before the first change and a `stop` record at the end), and loads the
   pruned network from `best.json` to check it still answers every case.

## Run it

You need everything from [Start here](../README.md#-start-here) (Deno, Rust, and the NEAT-AI and
NEAT-AI-Backpropagation clones), plus two more clones next to this repository:

```bash
cd ..   # the folder that holds NEAT-AI-Examples
git clone https://github.com/stSoftwareAU/NEAT-AI-Ockham
git clone https://github.com/stSoftwareAU/NEAT-AI-scorer
cd NEAT-AI-Examples
./ockham_pruning/run.sh
```

The first run builds both Rust programs, which can take several minutes. After that, a run takes
about a minute. If either program is missing, `run.sh` stops and says which clone to add. You can
also point `NEAT_AI_OCKHAM_BINARY_PATH` at a `neat_ai_ockham` you built yourself.

## What you will see

The end of one run looked like this (your numbers will differ, because evolution is random and runs
in parallel):

```text
Evolved champion: error 0.0222
  before Ockham: 6 hidden neurons, 30 synapses
  after Ockham:  6 hidden neurons, 24 synapses
  score (higher is better): 0.9778 → 0.9844
  parity cases right: 16 of 16 → 16 of 16
  removals kept: 6; stopped because: scan-complete

Champion:        .ockham-pruning/champion.json
Pruned creature: .ockham-pruning/ockham/best.json
Ockham journal:  .ockham-pruning/ockham/experiments.jsonl
```

Read it like this:

- Ockham removed 6 of the 30 synapses, and the network still gets all 16 cases right.
- The score went up, which is the only reason Ockham keeps a change. Removing those synapses made
  the network's answers slightly closer to the targets as well as smaller.
- `scan-complete` means Ockham tried every candidate it found before the 60-second budget ran out.
- Sometimes Ockham keeps nothing. That is a valid result: it means evolution already produced a
  network where every part earns its place.

To see what Ockham tried, rather than only what it kept, run its report on the journal:

```bash
neat_ai_ockham report .ockham-pruning/ockham/experiments.jsonl
```

## How this differs from the Neuron Pruning example

[✂️ Neuron Pruning](../neuron_pruning/README.md) applies one fixed rule: it removes hidden neurons
whose output never changes and folds their effect into the neurons they feed. Ockham is a separate
program that can remove synapses as well as neurons, and it decides by measuring the score on the
training data rather than by a rule.

## Things to try

- Raise `targetError` in `DEFAULT_OCKHAM_PRUNING_OPTIONS` (in `ockham_pruning.ts`) to stop evolution
  earlier. A rougher champion usually leaves Ockham more to remove.
- Change `seed` and compare how much different runs can be trimmed.
- Open `champion.json` and `best.json` side by side to see which synapses went.

## Files

| File                                 | What it is                                                                 |
| ------------------------------------ | -------------------------------------------------------------------------- |
| `ockham_pruning.ts`                  | The example: make data, evolve, save, run Ockham, read the results.        |
| `ockham_pruning_test.ts`             | Tests for reading the journal and for stopping when Ockham fails.          |
| `run.sh`                             | Finds or builds `neat_ai_ockham` and `rust_scorer`, then runs the example. |
| `../common/ensure_neat_ai_ockham.sh` | Finds or builds `neat_ai_ockham` from a NEAT-AI-Ockham clone.              |

The parity data comes from
[`../adaptive_mutation/classification_task.ts`](../adaptive_mutation/classification_task.ts), which
the Adaptive Mutation example also uses.
