# 🤖 AGENTS.md — Guidelines for Humans and AI Agents

## 🇦🇺 Language

Use Australian English spelling in all code, comments, and documentation (e.g. colour, behaviour,
organisation, favour, metre, centre).

## 🧪 Testing Philosophy

Every test in this project must be a **"what" test** — it verifies _what_ the code produces
(outputs, side effects, structure), never _how_ it produces it.

### ✅ "What" tests (good)

- Call a function with known input and assert the output value.
- Create a creature, activate it, and check that the result is finite.
- Generate data files and verify their existence and size.
- Remove a neuron and confirm the creature still validates and produces different output

### ❌ "How" tests (bad — do not write these)

- Grep source code for a pattern or function name.
- Assert that one function calls another.
- Check that a specific algorithm or data structure is used internally.
- Inspect function bodies or count lines of code.
- Assert that a result _is_ the very object that went in. That pins how it was made, not what came
  out. Assert what the result does instead
  ([#725](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/725)).
- Pin a renderer's exact colour hex literals — or any other expected value pasted straight from
  current output — when the contract is structural. Select SVG elements by their semantic `class`
  hook and assert the _behaviour_ instead: each category gets a distinct fill, the two series use
  different strokes, the car's fill changes once it crosses the flag. A legitimate restyle must not
  turn a test red ([#726](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/726)).

**Why?** "How" tests break whenever the implementation is refactored, even when behaviour is
unchanged. They add maintenance cost without catching real bugs.

### 🧬 Never write a creature's JSON by hand

A creature's JSON is a plain value, not a boundary. Written by hand in a test it agrees with
whatever the test asserts, and hides a misspelt or missing field. Make a real one: `Creature::new`
or `Creature::with_layers` with a seeded random source, or [`by_hand::network`](common/by_hand.rs)
when the neurons matter ([#722](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/722)).

## 🌱 No warm starts — evolution must start from random noise

Every in-scope example in this repository starts evolution from **uniform-random noise**. That is
the whole point of these demos: gen 1 is barely better than chance, and the captured milestones
(typically generations 1, 10, 100, 1000, and 10000) show the network climbing from there to a
competent solution. Telling the noise → competent story is non-negotiable for an in-scope example —
without it the demo loses its narrative.

### What counts as a warm start

Any of the following disqualifies the first generation as "random noise":

- A pretrained champion JSON loaded from disk and used to seed the population.
- A hand-crafted starting topology (specific neurons, layers, or wiring chosen by the author).
- Hand-crafted starting weights or biases — anything other than uniformly random initialisation.
- A resumed saved population or checkpoint restored from a previous run.
- Any other non-uniform-random initialisation of the first generation.

### The story we tell

Gen 1 is little better than noise; the example evolves to a competent solution from there. The
captured milestones (typically generations 1, 10, 100, 1000, and 10000) are the demo — they show the
network growing structure and finding weights as evolution progresses. An example reads them from
the notes that `evolve` sends to its caller (`neat_ai::evolve::events`); see
[#298](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/298) for the decision record.

### In-scope examples (must start from random noise)

These examples exist to demonstrate evolution from noise → competent and must obey the policy:

- `xor_classification` (Rust) — its first run starts from `Creature::for_dataset` with
  `BINARY_CROSS_ENTROPY` (issue #520): random weights, a LOGISTIC output. Every later run carries on
  from the champion of the one before, which is what the example shows.
- `cart_pole` (Rust) — starts from `Creature::new(4, 1, …)`, with random weights.
- `snake_game` (Rust) — starts from `Creature::new(5, 3, …)`, with random weights.
- `mnist_classification` (Rust) — starts from `Creature::with_layers`, with random weights.
- `stock_market` (Rust) — starts from `Creature::for_dataset`, with random weights.
- `lunar_lander` (Rust) — starts from the best sixty of a thousand random networks, which it makes
  itself. Nothing in them comes from an earlier run.
- `tsp_constructive` (Rust) — starts from `Creature::new(3, 1, …)`, with random weights.
- `tsp_two_opt` (Rust) — starts from `Creature::new(2, 1, …)`, with random weights.
- `mountain_car` (Rust) — starts from `Creature::new(2, 3, …)`, with random weights.
- `maze_navigation` (Rust) — starts from `Creature::new(5, 4, …)`, with random weights.
- `adaptive_mutation` (Rust) — starts from `Creature::for_dataset`, with random weights. Measuring
  the rule itself needs no evolution.

### Exempt examples (hand-crafted state IS the demo)

These examples demonstrate specific techniques where hand-crafted or pre-existing state is the
entire point of the demo, so the no-warm-start policy does not apply:

- `crispr_injection` (Rust) — hands NEAT-AI pieces of DNA that were designed by hand. Evolution
  itself starts from `Creature::for_dataset`, with random weights.
- `neuron_pruning` (Rust) — its training data are the answers of a network made by hand. Evolution
  itself starts from sixteen hidden neurons with random weights, far more than the task needs, so
  that there is something to prune.
- `discovery` (Rust) — its training data are the answers of a network made by hand. Evolution itself
  starts from `Creature::new(4, 1, …)`, with no hidden neurons (issue #207).
- `discovery_at_scale` (Rust) — its training data are the answers of random networks.
  **Factory-adoption exception (issue #535, factory-adoption tracker #517):** the first network
  comes from `Creature::for_dataset` with `BINARY_CROSS_ENTROPY`, so the output is a LOGISTIC, as
  the teachers' is. Its weights are random.
- `intelligent_design` (Rust) — evolves a creature from a minimal seed, then systematically
  optimises activation functions on the evolved champion (audited under #214); listed here because
  the squash improvement scan operates on a hand-curated creature, even though the seed itself is
  `Creature::new(4, 1, …)`.
- `crossover` (Rust) — breeds two parents that were made by hand. They live **outside** the NEAT
  seed, so the no-warm-start exemption still holds. Its evolution step is a **factory-adoption
  exception (issue #537, factory-adoption tracker #517):** the seed comes from
  `Creature::for_dataset` with `BINARY_CROSS_ENTROPY`, so the output is a LOGISTIC, as the teacher's
  is. Its weights are random.
- `memetic_evolution` (Rust) — the searches of its second step run outside any NEAT-AI evolution
  loop, from random weights. Its evolution step is a **factory-adoption exception (issue #536,
  factory-adoption tracker #517):** the first network comes from `Creature::for_dataset` with
  `BINARY_CROSS_ENTROPY`, so the output is a LOGISTIC, as the teacher's is. Its weights are random.
- `mcmc_acceptance` (Rust) — the walk of its first step runs outside any NEAT-AI evolution loop. Its
  evolution step starts from `Creature::new(3, 1, …)`: random weights and no hidden neurons.
- `synthetic_synapse` (Rust) — trains networks that are sparse on purpose, with random weights.
  There is no evolution in it.
- `evolution_showcase` (Rust) — a long run. **Factory-adoption exception (issue #534,
  factory-adoption tracker #517):** the first network comes from `Creature::for_dataset`, with the
  cost `MSE`: an `IDENTITY` output that starts at the average answer, a small hidden layer, and
  He/Xavier scaling of the random weights. Adopting the factory _is_ the demonstration, and all
  further growth still comes from evolution's own mutations.

### Enforcement

The no-warm-start policy is enforced by **review and agent instructions** — humans and AI agents
read this section before touching an example. It is **not** enforced by a CI test, because the only
way a test could detect a warm start is by inspecting source code for specific patterns (e.g.
`Creature::from_json`, hand-coded synapse arrays). That would be a "how" test and is explicitly
forbidden by the [Testing Philosophy](#-testing-philosophy) above.

If you are adding or modifying an in-scope example, confirm in the PR description that the first
generation is initialised from uniform-random noise.

### Milestone-sanctioned exception — NEAT-AI factory adoption (#517)

The factory-adoption tracker ([#517](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/517))
deliberately departs from the no-warm-start policy: examples migrated to `Creature::for_dataset` (or
its sibling `Creature::for_problem`) have a factory-derived topology and weight-init scaling before
evolution begins, instead of a bare `Creature::new`.

Seed weights and biases remain random — only topology and scaling are factory-derived — and all
structural growth beyond the seed still comes from the unchanged mutation operators. Every
factory-adoption PR must call out the deliberate departure in its summary. See
[`docs/factory_adoption.md`](docs/factory_adoption.md) for the per-example adoption status and the
group-by-group decisions for supervised (A), RL/control (B), and mechanic-demo (C) examples.

## ⚡ Unit tests measure no time

Tests run beside each other, so any time they measure is unreliable.

1. **No timing assertions in tests.** A test that compares two moments in time belongs in a program
   that is run by itself.
2. **Do not make a performance test faster by giving it less to do.** That defeats its purpose.

## ✍️ Writing Tests

- An example's tests are in its own file, in `#[cfg(test)] mod tests`, and so are those of the
  modules in `common/`. `cargo test --release --all-targets` runs them.
- The checks of the documents, scripts and workflows are in the crate `checks/`.
  `cargo test --package neat-ai-examples-checks` runs them in seconds.
- Give a test a name that says what must hold.
- Each test must exercise real code: call a function with test data, and assert on results, exit
  codes, or side effects.
- Write files only to a temporary folder, so that tests never change the working tree.
- Seed what is random. Two kinds of processor can still take a seeded evolution different ways, so
  ask for a result that most seeds reach, or try several.

## ✅ Running Quality Checks

Run `./quality.sh` before merging. It executes linting, formatting, unit tests, and all example
programs. See [README.md](README.md#-quality-check) for full details.

## 📚 PR Summaries

Every PR summary lives at `docs/archive/pr-summaries/pr-summary-<PR>.md` — that directory is the
single canonical home for the archive, so a glob over it sees the whole corpus
([#792](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/792)). Never write a summary to
`docs/` or `docs/archive/` directly. Links from a summary back to a repository file are relative to
the summary, so the repository root is `../../../` (e.g. `../../../AGENTS.md`) and shared assets are
under `../../screenshots/`.

## 📦 Shared Utilities

The `common/` folder is the Rust library `neat_ai_examples`, which every example may use. Reach for
these before writing the same thing again in a new example. A module belongs there once two examples
need it.

| Module                    | Purpose                                                                                      |
| ------------------------- | -------------------------------------------------------------------------------------------- |
| `common/by_hand.rs`       | A network from tables of neurons and synapses, for teachers made by hand.                    |
| `common/training_data.rs` | Random inputs and a teacher's answers as a `.bin` file, and a first network that suits them. |
| `common/trainer.rs`       | NEAT-AI's trainer, for one network without evolution.                                        |
| `common/run_chart.rs`     | The chart that sums up one evolution.                                                        |
| `common/line_chart.rs`    | A chart of lines over whole numbers, with a log scale.                                       |
| `common/film.rs`          | A film of what a network did, as an SVG picture that moves.                                  |
| `common/grid.rs`          | Steps on a board of cells, for the games that are played on one.                             |
| `common/cities.rs`        | Maps of cities, and how long a tour through them is.                                         |
| `common/seeds.rs`         | The same options with ten seeds, for tests that must not hang on one lucky run.              |

### Downloading data

One example downloads something: [`mnist_classification/digits.rs`](mnist_classification/digits.rs).
An example that needs a dataset does as it does:

- The address is a constant in the source and starts with `https://`. Never take it from a file, an
  argument or the environment ([#420](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/420)).
- The bytes go to a `.part` file, which gets its final name only once all of them are there. So a
  download that was cut short never looks complete
  ([#421](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/421)).
- A file that is already there is not downloaded again. Every run checks its SHA-256 digest before
  it reads it.

### Progress of an evolution

Chart what `evolve` tells its caller, or the milestones of episodes, and keep the number of points
small. See [#298](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/298) for why the examples
don't draw every generation of a long run.

## 📂 Project Structure

```
<example>/
  <example>.rs                     — One example: a program in Rust, with its tests
  *.rs, *.json                     — What it is made of, where one file would be too long
  README.md                        — What it shows and how to run it

common/
  *.rs                             — What several examples share (see Shared Utilities)

Cargo.toml                         — Names every example and the release of NEAT-AI they use

docs/archive/pr-summaries/
  pr-summary-<PR>.md               — Every PR summary; the whole archive lives here (#792)

quality.sh                         — Runs all tests and examples
quality/bash_syntax.sh             — `bash -n` syntax gate for every *.sh file
scripts/family-pins.sh             — Moves NEAT-AI to its newest release; a copy of NEAT-AI-core's,
                                     never edit here
checks/                            — Checks on the documents, scripts and workflows
```
