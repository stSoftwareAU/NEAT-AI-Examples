# 🧠 NEAT-AI-Examples

<p align="center">
  <img width="720" src="https://raw.githubusercontent.com/stSoftwareAU/NEAT-AI/Develop/docs/brand/social-previews/neat-ai-examples.png" alt="NEAT-AI-Examples — worked TypeScript projects you can run today">
</p>

[![Quality Check](https://github.com/stSoftwareAU/NEAT-AI-Examples/actions/workflows/quality.yml/badge.svg?event=pull_request)](https://github.com/stSoftwareAU/NEAT-AI-Examples/actions/workflows/quality.yml)
[![Licence](https://img.shields.io/badge/licence-Apache%202.0-blue.svg)](LICENSE)
[![Deno](https://img.shields.io/badge/Deno-2.x-black?logo=deno)](https://deno.land/)

Worked examples for [`NEAT-AI`](https://github.com/stSoftwareAU/NEAT-AI), a library that builds
neural networks by evolution. NEAT stands for **NeuroEvolution of Augmenting Topologies**, the
algorithm published by Stanley & Miikkulainen in 2002: instead of fixing a network's shape by hand
and only learning its weights, NEAT breeds a population of networks and lets both the shape and the
weights evolve. Each example is a small program that makes its own data, so nothing has to be
downloaded except the libraries themselves (MNIST is the one example that fetches a public dataset).

**New to all this?** Read [👋 Start here](#-start-here) below, then run
[👋 Getting Started](getting_started/README.md). The rest of this page is a map of every example,
with a link to each one's full walkthrough.

> 🌱 **Random noise → competent network.** The control and classification examples here (XOR
> [exclusive OR], Cart-Pole, Lunar Lander, Mountain Car, Snake, Maze Navigation, MNIST [Modified
> National Institute of Standards and Technology handwritten-digit dataset], Stock Market) all start
> evolution from uniform-random noise. Generation 1 is barely better than chance; the **milestone
> stats** returned by `evolveDir` — and the `evolverl_milestone` events emitted by `evolveRL` —
> capture the running champion at milestone generations (typically 1, 10, 100, 1000, 10000) along
> with the final score so you can watch the network climb from there to a working solution. That arc
> — noise → competent — _is_ the demo. A handful of examples (CRISPR Injection, Neuron Pruning,
> Discovery, Intelligent Design, Crossover, Memetic Evolution, MCMC Acceptance, Synthetic Synapse,
> Adaptive Mutation, and the long-form Evolution Showcase) are exempt because hand-crafted or
> pre-existing state is the point of the demo. See
> [AGENTS.md](AGENTS.md#-no-warm-starts--evolution-must-start-from-random-noise) for the full
> policy. Milestone-only telemetry is the canonical surface — see
> [#298](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/298) for the decision record.

## 👋 Start here

These examples are written for teaching. You do not need to know neural networks beforehand: the
[Getting Started](getting_started/README.md) page explains the ideas (neurons, synapses, weights,
error, generations) in a few minutes, using the smallest complete program in this repository.

### What you need

[Getting Started](getting_started/README.md), [Ockham Pruning](ockham_pruning/README.md),
[Intelligent Design](intelligent_design/README.md),
[Evolution Showcase](evolution_showcase/README.md), [Discovery](discovery/README.md),
[Crossover](crossover/README.md) and [MCMC Acceptance](mcmc_acceptance/README.md) are in Rust, and
need only [Rust](https://rustup.rs/) and this repository:

```bash
git clone https://github.com/stSoftwareAU/NEAT-AI-Examples
cd NEAT-AI-Examples
cargo run --release --example getting_started
cargo run --release --example ockham_pruning
cargo run --release --example intelligent_design
cargo run --release --example evolution_showcase
cargo run --release --example discovery
cargo run --release --example crossover
cargo run --release --example mcmc_acceptance
```

The other examples are still in TypeScript, and move to Rust one by one
([#930](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/930)). They need more:

1. **[Deno](https://deno.land/) 2.x**, which runs the TypeScript examples. NEAT-AI's TypeScript is
   downloaded automatically from [JSR](https://jsr.io/@stsoftware/neat-ai) the first time you run an
   example.
2. **[Rust](https://rustup.rs/)**, because NEAT-AI's own library (which reads the options of
   evolution), its gradient training and its optional speed-ups are written in Rust and are built on
   your machine. JSR does not carry the Rust libraries.
3. **The NEAT-AI Rust repositories, cloned next to this one.** The example runners build them for
   you the first time (this takes a few minutes) and reuse the result afterwards:

```bash
mkdir neat-ai && cd neat-ai
git clone https://github.com/stSoftwareAU/NEAT-AI-Examples
git clone https://github.com/stSoftwareAU/NEAT-AI                   # required: NEAT-AI's own Rust library
git clone https://github.com/stSoftwareAU/NEAT-AI-Backpropagation   # required: gradient training
git clone https://github.com/stSoftwareAU/NEAT-AI-scorer            # optional: fast native scoring
git clone https://github.com/stSoftwareAU/NEAT-AI-Discovery         # optional: Discovery at Scale
cd NEAT-AI-Examples
./xor_classification/run.sh
```

The NEAT-AI clone is required only to build NEAT-AI's Rust library, `libneat_ai`; the TypeScript
your program imports still comes from JSR. Without that library `evolveDir`, `evolveDataSet`,
`evolveRL`, `scoreDir` and discovery stop with "NEAT-AI needs its Rust library".
NEAT-AI-Backpropagation is required because every `evolveDir` run trains some of its networks with
backpropagation, and NEAT-AI does that only in Rust. If either clone is missing, the runners stop
and say how to fix it. The other two are optional: without NEAT-AI-scorer, NEAT-AI scores networks
with its built-in WebAssembly engine; without NEAT-AI-Discovery, Discovery at Scale cannot run.

### A suggested order

1. [👋 Getting Started](getting_started/README.md): the five steps every program takes.
2. [🧠 XOR](xor_classification/README.md): the same problem with data on disk, progress saved
   between runs, and charts.
3. [🎢 Cart-Pole](cart_pole/README.md): learning by playing a game instead of from a table of
   answers.
4. [📈 Stock Market](stock_market/README.md) and [🔢 MNIST](mnist_classification/README.md): larger
   problems where evolution and gradient training work together.
5. Any of the 🛠 technique examples, each of which isolates one tool.
6. [✂️ Ockham Pruning](ockham_pruning/README.md): a first look at the separate Rust tools that
   improve a network after evolution.

## 🧭 Two Training Paradigms — Supervised vs Agent Evolution

NEAT-AI runs the same evolutionary loop two very different ways. Knowing which applies to your
problem is the difference between "this library fits" and "this library fits the next-door problem."

- **📊 Batch supervised** — the dataset is `(input, target)` rows that are independent of each
  other. Every creature scores against the **same** rows; fitness is aggregated error or accuracy.
  Used by XOR, MNIST, Stock Market, and the long-form Evolution Showcase.
- **🎮 Agent / episode-based** — each creature plays its own episode. The next observation depends
  on the creature's previous action, so once two creatures diverge they see entirely different
  observation streams. Fitness is the cumulative reward (or survival score) for the rollout. Used by
  `snake_game`, `cart_pole`, `lunar_lander`, `mountain_car`, and `maze_navigation`.

Both paradigms parallelise trivially: each creature's score (whether a sweep through rows or a fresh
episode rollout) is independent of every other creature's. The only state that has to be shared
across the population is the per-generation seed, so that fairness is preserved.

> **"Does NEAT-AI handle stream-of-observation games like Snake?"** Yes — see
> [`snake_game/README.md`](snake_game/README.md) for the canonical demonstration. Cart-Pole, Lunar
> Lander, Mountain Car, and Maze Navigation follow the same agent loop with different physics.

```mermaid
flowchart LR
    subgraph supervised ["📊 Batch supervised loop"]
        direction TB
        S1["dataset:<br/>fixed (input, target) rows"]
        S2["score(creature, all rows)<br/>= aggregate error"]
        S3["select &amp; mutate<br/>population"]
        S1 --> S2 --> S3 --> S2
    end

    subgraph agent ["🎮 Agent / episode loop"]
        direction TB
        A1["population:<br/>for each creature"]
        A2["rollout episode:<br/>for tick in episode"]
        A3["observe → activate → step"]
        A4["fitness =<br/>cumulative reward"]
        A5["select &amp; mutate<br/>population"]
        A1 --> A2 --> A3 --> A3
        A3 --> A4 --> A5 --> A1
    end

    style supervised fill:#fff3cd,stroke:#f5a623,color:#333
    style agent fill:#d4edda,stroke:#28a745,color:#333
    style S1 fill:#3498db,stroke:#333,color:#fff
    style S2 fill:#3498db,stroke:#333,color:#fff
    style S3 fill:#3498db,stroke:#333,color:#fff
    style A1 fill:#27ae60,stroke:#333,color:#fff
    style A2 fill:#27ae60,stroke:#333,color:#fff
    style A3 fill:#27ae60,stroke:#333,color:#fff
    style A4 fill:#27ae60,stroke:#333,color:#fff
    style A5 fill:#27ae60,stroke:#333,color:#fff
```

The remaining examples (`intelligent_design`, `discovery`, `discovery_at_scale`, `crossover`,
`crispr_injection`, `mcmc_acceptance`, `memetic_evolution`, `synthetic_synapse`, `neuron_pruning`,
`adaptive_mutation`, `suggest_improvements`) are tagged **🛠 technique** — they demonstrate a single
operator or algorithm rather than a complete training paradigm.

> 📖 **Deeper read.** [`docs/event-driven-evolution.md`](docs/event-driven-evolution.md) maps every
> example to its paradigm and to the NEAT-AI evolution API it should call (`Creature.evolveDir()`
> for supervised batch, `Creature.evolveRL()` for event-driven), explains why the two loops cannot
> share a scoring path, and tracks the migration status of the five event-driven examples.

## 🚀 Beyond Standard NEAT — what NEAT-AI ships

NEAT-AI is a substantial **superset** of the textbook Stanley & Miikkulainen (2002) algorithm. The
original paper described topology-and-weight neuroevolution; NEAT-AI keeps that core and layers on a
broad set of techniques drawn from modern deep learning, Bayesian inference, and engineering
practice. The list below summarises each capability in one line and points at the demo in this repo
that exercises it (where one exists).

- 🎓 **Backpropagation** — gradient training of the evolved weights and biases, run by the Rust
  trainer in [NEAT-AI-Backpropagation](https://github.com/stSoftwareAU/NEAT-AI-Backpropagation) on
  the same creature that evolution produces. `evolveDir` trains a share of each generation
  automatically, so every supervised example uses it. Demonstrated most visibly by
  [🔢 MNIST](mnist_classification/README.md) and [📈 Stock Market](stock_market/README.md).
- 🧠 **Memetic evolution** — maintain an archive of the fittest weight vectors and re-seed the
  population from it to shrug off mini-batch noise. Demonstrated by
  [🧠 Memetic Evolution](memetic_evolution/README.md).
- 🌡️ **MCMC mutation acceptance** — an option that puts changes of weights and biases to the
  Metropolis-Hastings rule: one that makes them larger is kept by chance, and less often as the run
  cools. Demonstrated by [🌡️ MCMC Acceptance](mcmc_acceptance/README.md).
- 🔬 **GPU-accelerated Discovery** — defect-driven structural mutation that brings _a bit of science
  to the structural changes_: detect saturated, dead, dormant, and bottleneck neurons and target
  mutations at them, with the heavy search loop running through a Rust FFI backed by GPU compute.
  [🔍 Discovery](discovery/README.md) explains it, and shows what evolution finds without it.
- 🧬 **Synthetic synapse training** — densify an evolved sparse creature with zero-weight synapses,
  train them, then prune the unused edges so behaviour is preserved at lower complexity.
  Demonstrated by [🧬 Synthetic Synapse](synthetic_synapse/README.md).
- 🔀 **Advanced breeding** — crossover that gives two parents that grew up apart the same names for
  neurons with the same connections, so that a child can have the best of both, plus
  [🧬 CRISPR Injection](crispr_injection/README.md) for hand-crafted gene splicing into a stalled
  population. Demonstrated by [🔀 Crossover](crossover/README.md) and the CRISPR demo above.
- 🔮 **Predictive coding (opt-in)** — score creatures partly on how well their internal activations
  predict the next observation, biasing evolution toward forward models that compress the
  environment. Upstream feature; not yet isolated as a stand-alone demo here — see upstream
  COMPARISON.md.
- 🎛️ **Hyperparameter self-adaptation** — mutation rates, MCMC temperature, and crossover share
  adapt online during a run, freeing the user from hand-tuning per task. The size-driven topology
  policy is demonstrated by [🧬 Adaptive Mutation](adaptive_mutation/README.md).
- 📈 **Adaptive population sizing** — population size is not fixed; the runtime grows or shrinks it
  based on diversity and stagnation signals. Upstream feature; effects are visible across every
  evolution-driven example in this repo.
- 📦 **ONNX export** — trained creatures can be exported to the ONNX (Open Neural Network Exchange)
  format and loaded by any ONNX-compatible runtime, decoupling deployment from Deno. Upstream
  feature; not yet isolated as a stand-alone demo here — see upstream COMPARISON.md.
- 🔁 **Transfer learning** — re-use a creature trained on one task as the seed for a related task,
  preserving learnt weight structure rather than re-evolving from scratch. Closely related to
  [🧠 Memetic Evolution](memetic_evolution/README.md), which seeds from a fittest archive.
- ✂️ **Constant-activation neuron pruning** — remove neurons whose activations don't vary, folding
  their bias contribution into downstream neighbours so the output is unchanged. Demonstrated by
  [✂️ Neuron Pruning](neuron_pruning/README.md).
- 💾 **Binary `.bin` training stream** — chunked binary on-disk format for fast, large-data
  evolution; samples stream straight off the cache without per-row JSON parsing overhead. Upstream
  feature in `neat-core`; surfaces in this repo through the data-heavy supervised examples
  ([🔢 MNIST](mnist_classification/README.md), [📈 Stock Market](stock_market/README.md)).

```mermaid
flowchart TB
    subgraph search ["🔎 search"]
        MCMC2["🌡️ MCMC acceptance"]
        ADAPT["🎛️ Hyperparameter<br/>self-adaptation"]
        POP["📈 Adaptive<br/>population sizing"]
    end

    subgraph training ["🎓 training"]
        BP["🎓 Backpropagation<br/>SGD + momentum,<br/>L1/L2, dropout, K-fold"]
        MEME2["🧠 Memetic evolution"]
        XFER["🔁 Transfer learning"]
        PRED["🔮 Predictive coding"]
    end

    subgraph structure ["🧬 structure"]
        DISC2["🔬 GPU-accelerated<br/>Discovery"]
        SYN["🧬 Synthetic synapse"]
        BREED["🔀 Advanced breeding<br/>+ CRISPR injection"]
        PRUNE["✂️ Neuron pruning"]
    end

    subgraph scale ["⚡ scale"]
        BIN["💾 Binary .bin<br/>training stream"]
    end

    subgraph interop ["🔌 interop"]
        ONNX["📦 ONNX export"]
    end

    EX_MNIST["🔢 MNIST"]
    EX_STOCK["📈 Stock Market"]
    EX_MEME["🧠 Memetic Evolution"]
    EX_MCMC["🌡️ MCMC Acceptance"]
    EX_DISC["🔍 Discovery /<br/>🔬 Discovery at Scale"]
    EX_SYN["🧬 Synthetic Synapse"]
    EX_CROSS["🔀 Crossover /<br/>🧬 CRISPR Injection"]
    EX_ADAPT["🧬 Adaptive Mutation"]
    EX_PRUNE["✂️ Neuron Pruning"]

    BP --> EX_MNIST
    BP --> EX_STOCK
    BIN --> EX_MNIST
    BIN --> EX_STOCK
    MEME2 --> EX_MEME
    XFER --> EX_MEME
    MCMC2 --> EX_MCMC
    DISC2 --> EX_DISC
    SYN --> EX_SYN
    BREED --> EX_CROSS
    ADAPT --> EX_ADAPT
    PRUNE --> EX_PRUNE

    style search fill:#fff3cd,stroke:#f5a623,color:#333
    style training fill:#d4edda,stroke:#28a745,color:#333
    style structure fill:#d6eaff,stroke:#3498db,color:#333
    style scale fill:#fde2e2,stroke:#e74c3c,color:#333
    style interop fill:#e8d6ff,stroke:#9b59b6,color:#333
```

> 📚 **See
> [upstream `COMPARISON.md`](https://github.com/stSoftwareAU/NEAT-AI/blob/Develop/COMPARISON.md) for
> the full taxonomy** of capabilities — including the textbook NEAT baseline, deep-learning
> additions, Bayesian additions, and engineering features — with citations and per-feature notes.

## 🧬 Examples at a Glance

| Example                                                   | Paradigm      | What it shows                                                                                                                                                                                                                                             | How to run                                         |
| --------------------------------------------------------- | ------------- | --------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | -------------------------------------------------- |
| [👋 Getting Started](getting_started/README.md)           | 📊 supervised | The smallest complete program, and the first in Rust: make a random network, evolve it on XOR, ask it for answers, then save it and load it again. Start here.                                                                                            | one `cargo` command                                |
| [🧠 XOR](xor_classification/README.md)                    | 📊 supervised | The "Hello World" of neuroevolution — evolve a tiny network that learns the XOR truth table, plus a milestone-stats chart of best score and topology growth at the milestone generations returned by `evolveDir`.                                         | `./xor_classification/run.sh`                      |
| [🎢 Cart-Pole](cart_pole/README.md)                       | 🎮 agent      | Evolve a controller that balances an inverted pole on a moving cart, render the run as an SVG strip, and chart the `evolverl_milestone` stats (best score, neuron / synapse counts) at each milestone generation.                                         | `./cart_pole/run.sh`                               |
| [🚀 Lunar Lander](lunar_lander/README.md)                 | 🎮 agent      | Evolve a controller that lands a 2D lunar lander softly on a marked pad with limited fuel, plus a milestone-stats chart of best score and topology growth at the `evolverl_milestone` generations emitted by `evolveRL`.                                  | `./lunar_lander/run.sh`                            |
| [🚗 Mountain Car](mountain_car/README.md)                 | 🎮 agent      | Evolve a swing-up controller that drives an under-powered car up a sinusoidal hill to the goal flag.                                                                                                                                                      | `./mountain_car/run.sh`                            |
| [🐍 Snake](snake_game/README.md)                          | 🎮 agent      | Evolve a controller that plays the classic Snake grid game and render the playthrough as an animated SVG.                                                                                                                                                 | `./snake_game/run.sh`                              |
| [🗺️ Maze Navigation](maze_navigation/README.md)           | 🎮 agent      | Evolve an agent to navigate a fixed grid maze from start to goal using local wall + heading sensors.                                                                                                                                                      | `./maze_navigation/run.sh`                         |
| [📍 TSP Constructive](tsp_constructive/README.md)         | 🗺️ routing    | Evolve a NEAT controller that builds a TSPLIB tour one city at a time by picking from the K-nearest unvisited cities; renders the champion tour SVG and the milestone-stats chart.                                                                        | `./tsp_constructive/run.sh`                        |
| [🧭 TSP 2-Opt](tsp_two_opt/README.md)                     | 🗺️ routing    | Evolve a learned 2-opt local-search operator that improves a nearest-neighbour seed tour within a fixed swap budget; renders the seed vs improved tour side-by-side.                                                                                      | `./tsp_two_opt/run.sh`                             |
| [🧬 Intelligent Design](intelligent_design/README.md)     | 🛠 technique   | Systematically swap activation functions on hidden neurons to find better squashes than random mutation.                                                                                                                                                  | `cargo run --release --example intelligent_design` |
| [🔍 Discovery](discovery/README.md)                       | 🛠 technique   | Find a structure for a network from nothing but answers, starting with no hidden neurons, and compare it with the network that gave them.                                                                                                                 | `cargo run --release --example discovery`          |
| [🔬 Discovery at Scale](discovery_at_scale/README.md)     | 🛠 technique   | Evolve a 9-neuron minimal seed via `evolveDir` until it reproduces the labels of a moderately-large hand-crafted reference creature; the milestone summary's seed-vs-final topology bars show how much hidden structure NEAT-AI added on top of the seed. | `./discovery_at_scale/run.sh`                      |
| [🔀 Crossover](crossover/README.md)                       | 🛠 technique   | Breed a mother and a father that are each half right into a child that is right, and see why two strangers need their neurons matched first.                                                                                                              | `cargo run --release --example crossover`          |
| [🧬 CRISPR Injection](crispr_injection/README.md)         | 🛠 technique   | Splice a hand-crafted "edit gene" into a stalled population mid-evolution and visualise the fitness lift.                                                                                                                                                 | `./crispr_injection/run.sh`                        |
| [📈 Stock Market](stock_market/README.md)                 | 📊 supervised | Evolve a tiny network that predicts next-period S&P 500 direction from a window of recent returns.                                                                                                                                                        | `./stock_market/run.sh`                            |
| [🔢 MNIST](mnist_classification/README.md)                | 📊 supervised | Evolve a 784 → 10 logistic classifier on the full 28×28 MNIST training set (60 000 images) and render an animated grid of predictions.                                                                                                                    | `./mnist_classification/run.sh`                    |
| [🌡️ MCMC Acceptance](mcmc_acceptance/README.md)           | 🛠 technique   | See when a search should take a step down, in a walk that finds the best share by itself and in a real run of NEAT-AI.                                                                                                                                    | `cargo run --release --example mcmc_acceptance`    |
| [🧠 Memetic Evolution](memetic_evolution/README.md)       | 🛠 technique   | Compare evolutions with and without seeding from an archive of the fittest creatures' weights.                                                                                                                                                            | `./memetic_evolution/run.sh`                       |
| [🧬 Synthetic Synapse](synthetic_synapse/README.md)       | 🛠 technique   | Densify an evolved sparse creature with zero-weight synthetic synapses, train, then prune the unused edges.                                                                                                                                               | `./synthetic_synapse/run.sh`                       |
| [✂️ Neuron Pruning](neuron_pruning/README.md)             | 🛠 technique   | Remove neurons whose activations don't vary, folding their bias contribution into downstream neighbours.                                                                                                                                                  | `./neuron_pruning/run.sh`                          |
| [✂️ Ockham Pruning](ockham_pruning/README.md)             | 🛠 technique   | Evolve a parity network, then hand it to NEAT-AI-Ockham, which removes synapses and neurons only when the score improves.                                                                                                                                 | one `cargo` command                                |
| [🧬 Adaptive Mutation](adaptive_mutation/README.md)       | 🛠 technique   | Visualise how the mutation operator distribution shifts from topology to weights as a creature grows.                                                                                                                                                     | `./adaptive_mutation/run.sh`                       |
| [💡 Suggest Improvements](suggest_improvements/README.md) | 🛠 technique   | Analyse the project and emit categorised improvement suggestions you can file as GitHub issues.                                                                                                                                                           | `./suggest_improvements/run.sh`                    |
| [🌱 Evolution Showcase](evolution_showcase/README.md)     | 📊 supervised | A long run from a first network that `Creature::for_dataset` makes for the data. It tells how the score rises and the networks grow, and ends at the target error.                                                                                        | `cargo run --release --example evolution_showcase` |

## 🌟 Unique Features Showcase

NEAT-AI ships several capabilities that you don't routinely find in other neuroevolution libraries.
The demos below each isolate one such capability so you can see, in a single render, what it does.
Follow the link in each row for the full walkthrough.

| Feature                            | Demo                                                  | What it shows                                                                                                                                                                                                                                                 | Screenshot                                                                                                                                                                                                 |
| ---------------------------------- | ----------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| Minimal-seed evolution at scale    | [🔬 Discovery at Scale](discovery_at_scale/README.md) | Evolve a `new Creature(6, 3)` minimal seed until it reproduces the labels of a moderately-large hand-crafted reference creature; the milestone summary's seed-vs-final topology bars show how much hidden structure NEAT-AI added on top of the minimal seed. | ![Discovery at Scale — milestone summary with seed-vs-final topology bars showing hidden neurons and synapses added on top of the minimal seed](docs/screenshots/discovery_at_scale/evolution_summary.svg) |
| Densify-then-prune training        | [🧬 Synthetic Synapse](synthetic_synapse/README.md)   | Add zero-weight synthetic synapses to an evolved sparse creature, train them, then prune the unused edges so behaviour is preserved at lower complexity.                                                                                                      | ![Synthetic Synapse — densify-then-prune render showing added zero-weight synapses, post-train weights, and the final pruned topology](docs/screenshots/synthetic_synapse.svg)                             |
| Size-driven mutation policy        | [🧬 Adaptive Mutation](adaptive_mutation/README.md)   | Topology growth from a minimal seed: NEAT adds hidden neurons / synapses early on, and the analytic policy curve `p(topology)` collapses toward zero as size rises (audited under #212).                                                                      | ![Adaptive Mutation — measured size climbing while the analytic p(topology) collapses toward zero](docs/screenshots/adaptive_mutation.svg)                                                                 |
| Constant-activation neuron pruning | [✂️ Neuron Pruning](neuron_pruning/README.md)         | Remove neurons whose activations don't vary, folding their bias contribution into downstream neighbours so output is unchanged.                                                                                                                               | ![Neuron Pruning — pruned neurons greyed out, coral arrows indicating the bias-fold contribution to surviving downstream neighbours](docs/screenshots/neuron_pruning.svg)                                  |
| Hand-crafted gene injection        | [🧬 CRISPR Injection](crispr_injection/README.md)     | Splice a hand-crafted "edit gene" into a stalled population mid-evolution and visualise the fitness lift after injection.                                                                                                                                     | ![CRISPR Injection — gene topology and best-fitness curve with a vertical marker at the injection generation](docs/screenshots/crispr_injection.svg)                                                       |
| Adaptive Metropolis-Hastings       | [🌡️ MCMC Acceptance](mcmc_acceptance/README.md)       | A walk changes its temperature after every step until it takes 23.4% of them.                                                                                                                                                                                 | ![MCMC Acceptance — moving-average acceptance rate cooling toward the 23.4% optimum with an overlaid temperature schedule](docs/screenshots/mcmc_acceptance.svg)                                           |
| Archive-seeded memetic evolution   | [🧠 Memetic Evolution](memetic_evolution/README.md)   | Maintain an archive of the fittest weight vectors and re-seed the population from it to shrug off mini-batch noise.                                                                                                                                           | ![Memetic Evolution — memetic vs control fitness curves with green dashed markers at the generations where memetic seeds were applied](docs/screenshots/memetic_evolution.svg)                             |

## 📸 Screenshots

Each control / classification example renders a deterministic SVG you can preview here without
running the code locally.

### 🧠 XOR — decision boundary

![XOR decision boundary — a 2D scatter of the four XOR truth-table points overlaid on the champion network's learnt decision surface](docs/screenshots/xor_decision_boundary.svg)

The champion network's learnt decision surface, sampled across the unit square. The four XOR
truth-table points sit on opposite corners of the boundary.

### 🎢 Cart-Pole — balancing run

![Cart-Pole champion run — a horizontal strip of frames showing the cart sliding under a balanced inverted pole](docs/screenshots/cart_pole.svg)

A horizontal strip of simulation frames from the champion's run. Each frame shows the cart's
position and the pole angle at that timestep.

### 🚀 Lunar Lander — descent trajectory

![Lunar Lander champion descent on an unseen validation scenario — the lander's trajectory above the lunar surface, ending with a colour-coded outcome badge in the top-right corner](docs/screenshots/lunar_lander.svg)

The lander's descent on a **representative held-out validation scenario** — not the canonical
training launch — so the SVG always shows the controller handling an unseen state. The marked pad
shows the target touchdown zone; the lander's tilt and thruster bursts trace the controller's
behaviour, and the top-right badge surfaces the per-scenario `landed` / `crashed` / `out_of_bounds`
/ `flying` outcome.

### 🚗 Mountain Car — swing-up to the summit

![Mountain Car champion run — an animated SVG of a car oscillating across a sinusoidal valley and finally cresting the goal flag](docs/screenshots/mountain_car.svg)

An under-powered car oscillates across a sinusoidal valley and finally crests the goal flag at
`x = 0.5`. The car icon animates along the recorded trajectory and changes colour the moment it
crosses the flag line, with a bottom progress bar marking the playhead.

### 🐍 Snake — animated playthrough

![Snake champion playthrough — an animated SVG of the snake moving across a 12×12 board, growing visibly when it eats food](docs/screenshots/snake_game.svg)

A NEAT-AI controller plays the classic Snake grid game on a 12×12 board. The snake is rendered as a
chain of rounded rectangles (a yellow head and green body); the food cell pulses via opacity
animation; the score counter ticks up via SMIL `<set>` overlays whenever the snake eats. A bottom
playhead progress bar sweeps left-to-right to mark the loop.

### 🗺️ Maze Navigation — agent traverses the maze

![Maze Navigation champion run — an animated SVG of a circle moving along a dotted footprint trail through a 12×12 grid maze from the start cell to a pulsing goal cell](docs/screenshots/maze_navigation.svg)

A NEAT-AI agent navigates a fixed 12×12 grid maze using only local sensors: four wall-distance
readings (N/E/S/W) and a packed unit-vector heading-to-goal. The agent renders as a circle that
animates along the recorded trajectory; a dotted breadcrumb polyline traces the path so the run
remains readable after the loop ends; the goal cell pulses via opacity animation when the agent
arrives.

### 📈 Stock Market — direction predictions

![Stock Market champion test window — an animated S&P 500 close-price line with four-colour ▲/▼ markers showing predicted-vs-realised direction at each bar](docs/screenshots/stock_market.svg)

The S&P 500 close-price polyline over the held-out test window. Four-colour ▲/▼ markers encode each
prediction-vs-outcome combination (green ▲ correct up, orange ▲ missed up; blue ▼ correct down, red
▼ missed down). A dashed play-head sweeps left-to-right so viewers can walk the controller's
decisions chronologically. **Teaching example only — not investment advice.**

### 🔢 MNIST — handwritten digit predictions

![MNIST champion grid — an animated 5×4 grid of test digits, each cell pulsing through several samples with green ✓ for correct and red ✗ for wrong predictions](docs/screenshots/mnist_classification.svg)

A 5 × 4 grid of held-out MNIST test digits. Each cell cross-fades through three samples over the
9-second loop, and the label below each cell shows `T:<true> P:<predicted>` — green when the
champion classifies correctly, red on a miss. Pixel intensity is rendered through a purple → teal →
yellow ramp.

### 🧬 CRISPR Injection — gene topology and fitness lift

![CRISPR gene injection — top panel shows two TANH hidden neurons spliced between two inputs and one output, bottom panel shows fitness vs generation with a vertical injection marker](docs/screenshots/crispr_injection.svg)

A combined snapshot of the CRISPR gene injection demo. The top panel shows the hand-crafted edit
gene's topology — two TANH hidden neurons connected to two inputs and the single output. The bottom
panel plots best fitness per generation across the experiment; a dashed red marker pinpoints the
generation at which the gene was spliced into the population, after which fitness lifts sharply as
the gene's incoming weights are tuned.

### 🌡️ MCMC (Markov chain Monte Carlo) Acceptance — cooling toward 23.4%

![The share of steps taken rises to 23.4% and stays around it, while the temperature rises and levels off](docs/screenshots/mcmc_acceptance.svg)

A walk over a hill that decides with the Metropolis-Hastings rule. The blue line is the share of the
latest 200 steps that it took, the orange line is its temperature on a log scale, and the green
dashed line is the 23.4% that is best for such a walk (Roberts, Gelman and Gilks, 1997). The walk
changes its temperature after every step until it takes that share.

### ✂️ Neuron Pruning — constant-activation removal

![Neuron pruning — pruned neurons greyed out, bias-fold arrows in coral](docs/screenshots/neuron_pruning.svg)

A single-panel topology diagram of the pre-prune creature with its deliberately-constant hidden
neurons greyed out and dashed; the synapses incident on those neurons are dimmed; coral arrows show
each pruned neuron's bias-fold contribution to its surviving downstream neighbours. A summary panel
beside the topology lists pre/post neuron counts, pre/post held-out scores, and the per-neuron
pruning report.

### 🧬 Adaptive Mutation — topology growth from a minimal seed

![Adaptive mutation rate — measured size climbs while the analytic p(topology) collapses toward zero](docs/screenshots/adaptive_mutation.svg)

A two-axis chart from the latest local run: NEAT-AI is seeded with `new Creature(4, 2)` (no hidden
hint) and evolved against a synthetic regression task with `targetError + timeoutMinutes:5` stop
conditions. The green left-axis curve is the **measured** creature size (neurons + synapses) per
generation — it climbs as NEAT mutates the topology. The orange right-axis curve is the analytic
policy probability `p(topology) = base / (1 + size / scale)` evaluated at the same per-generation
size — it collapses toward zero as size rises, exactly as the adaptive mutation policy intends.
Audited under [issue #212](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/212).

### 🌱 Evolution Showcase — milestone summary

![What the evolution showcase started with and what it came to: bars for the neurons and synapses, and numbers for the error, the score, the generations and the time](docs/screenshots/evolution_showcase/evolution_summary.svg)

The bars compare the first network, which NEAT-AI made for the data, with the champion. The numbers
beside them are the champion's error and score, and how long it took. See
[evolution_showcase/README.md](evolution_showcase/README.md).

### 🧠 Memetic Evolution — seeding from the fittest archive

![Memetic vs control fitness curves — the memetic curve outperforms the control by a measurable margin, with green dashed vertical markers at the generations where memetic seeds were applied](docs/screenshots/memetic_evolution.svg)

Two evolutions on the same synthetic weight-tuning task: the **blue** memetic run maintains an
archive of the top-K weight vectors observed so far (ranked by averaged fitness across many noisy
mini-batch evaluations) and periodically re-seeds its population from that archive; the **grey**
control run uses pure (μ + λ) elitism without an archive. Mini-batch noise causes occasional elite
drift, and the archive's averaged ranking lets the memetic run shrug it off. Green dashed vertical
markers pin the generations where memetic seeding was applied.

```mermaid
flowchart TD
    NEAT["🧠 NEAT-AI Library"]
    COMMON["📦 Common Utilities<br/>Shared data generation,<br/>scoring & directory setup"]

    XOR["🧠 XOR<br/>Hello World of NEAT —<br/>learn the XOR truth table"]
    CART["🎢 Cart-Pole<br/>Balance an inverted pole<br/>on a moving cart"]
    LUNAR["🚀 Lunar Lander<br/>Land softly on a flat<br/>pad with limited fuel"]
    MCAR["🚗 Mountain Car<br/>Swing up an under-powered<br/>car to crest the goal flag"]
    SNAKE["🐍 Snake<br/>Play the classic Snake<br/>grid game"]
    ID["🧬 Intelligent Design<br/>Optimise activation functions<br/>for hidden neurons"]
    DISC["🔍 Discovery<br/>Find a structure<br/>from answers alone"]
    CROSS["🔀 Crossover<br/>Breed a child that is better<br/>than both of its parents"]
    CRISPR["🧬 CRISPR Injection<br/>Splice a hand-crafted<br/>edit gene into a stalled<br/>population"]
    STOCK["📈 Stock Market<br/>Predict next-period S&P 500<br/>direction from prior returns"]
    MNIST["🔢 MNIST<br/>Classify handwritten digits<br/>from the full 28×28 input"]
    MCMC["🌡️ MCMC Acceptance<br/>When to keep a change<br/>for the worse"]
    MEME["🧠 Memetic Evolution<br/>Seed future generations<br/>from an archive of the<br/>fittest creatures"]
    SUGGEST["💡 Suggest Improvements<br/>Analyse project &<br/>generate suggestions"]

    NEAT --> COMMON
    COMMON --> XOR
    COMMON --> CART
    COMMON --> LUNAR
    COMMON --> MCAR
    COMMON --> SNAKE
    COMMON --> ID
    COMMON --> DISC
    COMMON --> CROSS
    COMMON --> CRISPR
    COMMON --> STOCK
    COMMON --> MNIST
    COMMON --> MCMC
    COMMON --> MEME
    COMMON --> SUGGEST

    style NEAT fill:#4a90d9,stroke:#333,color:#fff
    style COMMON fill:#f5a623,stroke:#333,color:#fff
    style XOR fill:#3498db,stroke:#333,color:#fff
    style CART fill:#9b59b6,stroke:#333,color:#fff
    style LUNAR fill:#1abc9c,stroke:#333,color:#fff
    style MCAR fill:#e67e22,stroke:#333,color:#fff
    style SNAKE fill:#27ae60,stroke:#333,color:#fff
    style ID fill:#7ed321,stroke:#333,color:#fff
    style DISC fill:#bd10e0,stroke:#333,color:#fff
    style CROSS fill:#e74c3c,stroke:#333,color:#fff
    style CRISPR fill:#bd10e0,stroke:#333,color:#fff
    style STOCK fill:#16a085,stroke:#333,color:#fff
    style MNIST fill:#34495e,stroke:#333,color:#fff
    style MCMC fill:#e67e22,stroke:#333,color:#fff
    style MEME fill:#2e86de,stroke:#333,color:#fff
    style SUGGEST fill:#50e3c2,stroke:#333,color:#fff
```

## 📦 Shared Utilities

The [`common/`](common/) module provides the building blocks every example reuses:

- 🎲 **`deterministic_random.ts`** — splitmix32-style seeded PRNG (pseudorandom number generator) so
  runs are reproducible across machines.
- 📊 **`synthetic_data.ts`** — `generateSyntheticData` and `scoreCreature`. Each example picks its
  own seed so data sets are independent but deterministic. It also owns the `evolveDir` binary
  record layout: `writeBinaryDataset(dataset, dataDir, inputCount, outputCount)` writes the
  single-file `training.bin` (inputs then targets, Float32, no header), and
  `generateNetworkDataset(target, size, seed)` labels uniform `[-1, 1]` inputs with a target
  network's own outputs.
- 📁 **`working_dirs.ts`** — `setupWorkingDirs` creates `data/`, `creatures/`, and `output/`
  subdirectories under a per-example hidden root and clears `output/` on each run.
- 🐘 **`large_creature.ts`** — `buildLargeCreature(opts)` constructs a deterministic creature with
  configurable input/hidden/output counts and connection density (defaults yield ~10,000 synapses)
  for size-adaptive demos.

```mermaid
flowchart BT
    subgraph common ["📦 common/"]
        RNG["🎲 deterministic_random.ts<br/>Seeded PRNG"]
        DATA["📊 synthetic_data.ts<br/>Data generation & scoring"]
        DIRS["📁 working_dirs.ts<br/>Directory setup"]
    end

    subgraph examples ["🧬 Example Modules"]
        XOR["🧠 xor_classification/"]
        CART["🎢 cart_pole/"]
        LUNAR["🚀 lunar_lander/"]
        MCAR["🚗 mountain_car/"]
        SNAKE["🐍 snake_game/"]
        ID["🧬 intelligent_design/"]
        DISC["🔍 discovery/"]
        CROSS["🔀 crossover/"]
        CRISPR["🧬 crispr_injection/"]
        STOCK["📈 stock_market/"]
        MNIST["🔢 mnist_classification/"]
        MCMC["🌡️ mcmc_acceptance/"]
        MEME["🧠 memetic_evolution/"]
        SUGGEST["💡 suggest_improvements/"]
    end

    RNG --> DATA
    common --> XOR
    common --> CART
    common --> LUNAR
    common --> MCAR
    common --> SNAKE
    common --> ID
    common --> DISC
    common --> CROSS
    common --> CRISPR
    common --> STOCK
    common --> MNIST
    common --> MCMC
    common --> MEME
    common --> SUGGEST

    style common fill:#fff3cd,stroke:#f5a623,color:#333
    style examples fill:#d4edda,stroke:#28a745,color:#333
    style RNG fill:#f5a623,stroke:#333,color:#fff
    style DATA fill:#f5a623,stroke:#333,color:#fff
    style DIRS fill:#f5a623,stroke:#333,color:#fff
```

## 📋 Prerequisites

- [Deno](https://deno.land/) 2.x.
- [Rust](https://rustup.rs/) (stable), to build the native libraries below.
- [NEAT-AI](https://github.com/stSoftwareAU/NEAT-AI) cloned next to this repository, for its Rust
  library. The runners build and install `libneat_ai` into `~/.cargo/lib` through NEAT-AI's
  `scripts/runlib.sh`; set `NEAT_AI_LIB_PATH` to use a library you built elsewhere (the file, or the
  folder it is in).
- [NEAT-AI-Backpropagation](https://github.com/stSoftwareAU/NEAT-AI-Backpropagation) cloned next to
  this repository. The runners build and install `libneat_ai_backpropagation` into `~/.cargo/lib`
  the first time; set `NEAT_AI_BACKPROP_LIB_PATH` to use a library you built elsewhere.
- Optional: [NEAT-AI-scorer](https://github.com/stSoftwareAU/NEAT-AI-scorer) cloned next to this
  repository for faster scoring.
- Discovery at Scale only: [NEAT-AI-Discovery](https://github.com/stSoftwareAU/NEAT-AI-Discovery)
  cloned next to this repository.

## ✅ Quality Check

Run linting, formatting, type checks, unit tests, and every example end-to-end:

```bash
./quality.sh
```

```mermaid
flowchart LR
    BASH["🐚 Bash Syntax<br/>quality/bash_syntax.sh"]
    PIN["📌 Deno Pin<br/>scripts/check-deno-pin.sh"]
    LINT["🔎 Lint<br/>deno lint"]
    FMT["✨ Format Check<br/>deno fmt --check"]
    CHECK["🧐 Type Check<br/>deno check"]
    TEST["🧪 Unit Tests<br/>deno test"]
    EX["🚀 Example Runners<br/>run.sh scripts"]
    PASS["✅ All Passed"]
    FAIL["❌ Failed"]

    BASH -->|pass| PIN
    PIN -->|pass| LINT
    LINT -->|pass| FMT
    FMT -->|pass| CHECK
    CHECK -->|pass| TEST
    TEST -->|pass| EX
    EX -->|pass| PASS
    BASH -->|fail| FAIL
    PIN -->|fail| FAIL
    LINT -->|fail| FAIL
    FMT -->|fail| FAIL
    CHECK -->|fail| FAIL
    TEST -->|fail| FAIL
    EX -->|fail| FAIL

    style BASH fill:#34495e,stroke:#333,color:#fff
    style PIN fill:#7f8c8d,stroke:#333,color:#fff
    style LINT fill:#3498db,stroke:#333,color:#fff
    style FMT fill:#9b59b6,stroke:#333,color:#fff
    style CHECK fill:#f39c12,stroke:#333,color:#fff
    style TEST fill:#e67e22,stroke:#333,color:#fff
    style EX fill:#1abc9c,stroke:#333,color:#fff
    style PASS fill:#2ecc71,stroke:#333,color:#fff
    style FAIL fill:#e74c3c,stroke:#333,color:#fff
```

A GitHub Actions workflow ([`.github/workflows/quality.yml`](.github/workflows/quality.yml)) runs
the same pipeline on every push and pull request to `Develop`. Failing checks block merges.

### Bash syntax gate

Bash has no compile step, so a syntax error in a committed `*.sh` file only surfaces when someone
runs it. [`quality/bash_syntax.sh`](quality/bash_syntax.sh) closes that gap: it parses every shell
script in the repository with `bash -n` (parse, never execute) and exits non-zero on the first
script that does not parse, naming every offender. `quality.sh` runs it locally, and the ShellCheck
workflow ([`.github/workflows/shellcheck.yml`](.github/workflows/shellcheck.yml)) runs it on every
pull request alongside the ShellCheck lint — ShellCheck is a linter, not the bash parser, so both
gates are needed. The script takes an optional root directory argument and fails loud when that root
is missing or the scan finds no scripts at all, so a broken discovery pattern can never report a
vacuous pass.

### Serial MNIST tests

The two MNIST evolveDir test files,
[`mnist_classification/evolve_integration_test.ts`](mnist_classification/evolve_integration_test.ts)
and
[`exploration_campaign_driver_test.ts`](mnist_classification/exploration_campaign_driver_test.ts),
share global WASM state, so `quality.sh` and the quality workflow run them one test per process
through [`quality/run_filtered_test.sh`](quality/run_filtered_test.sh). `deno test` exits 0 when a
`--filter` matches nothing, so the script reads deno's JUnit report and fails when no test ran. When
you rename or add a test in either file, update the filter lists in both `quality.sh` and
`quality.yml`. [`quality_filtered_test_test.ts`](quality_filtered_test_test.ts) fails when a test in
either file is run by no filter.

### Deno pin

The whole NEAT-AI family installs one Deno release, pinned in NEAT-AI-core's `.deno-version`. This
repository carries byte-for-byte copies of that file and of NEAT-AI-core's checker,
[`scripts/check-deno-pin.sh`](scripts/check-deno-pin.sh). The checker fails when `.deno-version` is
not one exact 2.9.x release, or when a `denoland/setup-deno` step in a workflow or local composite
action does not read `deno-version-file: .deno-version`. `quality.sh` runs it locally, and
[`.github/deno_pin_check_test.ts`](.github/deno_pin_check_test.ts) runs it in CI's unit tests. Never
edit either copy here; change NEAT-AI-core instead
([NEAT-AI-core#1059](https://github.com/stSoftwareAU/NEAT-AI-core/issues/1059)).

### Shared Deno environment setup

Every CI job that needs Deno sets it up through one local composite action,
[`.github/actions/setup-deno-env`](.github/actions/setup-deno-env/action.yml), rather than repeating
the block per job (Issue #682). The Deno version pin, the dependency cache recipe, and the
`deno install --frozen` policy therefore have a single source of truth — a version-policy change or
a manual SHA re-pin touches one file instead of six copies that could silently drift apart.

Jobs that only need the Deno binary (the audit and bump channels resolve or rewrite the lockfile
themselves) opt out of the cache and install with `install-deps: "false"`:

```yaml
- name: Set up Deno environment
  uses: ./.github/actions/setup-deno-env
  with:
    install-deps: "false" # omit for the default "true"
```

Each job still runs its own `actions/checkout` first — a local `./` action is unresolvable until the
repository is on disk.

```mermaid
flowchart LR
    subgraph JOBS["Jobs that need Deno"]
        SC[quality.yml<br/>static-checks]
        UT[quality.yml<br/>unit-tests]
        EX[quality.yml<br/>examples]
        AU[deno-audit.yml]
        OD[deno-outdated.yml]
        SU[deno-security-update.yml]
    end

    SC --> ACT
    UT --> ACT
    EX --> ACT
    AU --> ACT
    OD --> ACT
    SU --> ACT

    ACT["./.github/actions/setup-deno-env<br/>single version pin + cache key"]
    ACT --> DENO[denoland/setup-deno v2.x]
    ACT -->|install-deps: true| CACHE[Cache ~/.cache/deno]
    CACHE --> FROZEN[deno install --frozen]

    style ACT fill:#3498db,stroke:#333,color:#fff
    style DENO fill:#2ecc71,stroke:#333,color:#fff
    style FROZEN fill:#e67e22,stroke:#333,color:#fff
```

### Dependency-update channels

Dependency hygiene runs on three deliberately separate channels:

- **Routine version bumps** — [`deno-outdated.yml`](.github/workflows/deno-outdated.yml) runs
  `./bump-deps.sh` only when a pull request is opened against `Develop`. It has no cron, so routine
  refreshes never arrive as scheduled bot noise (Issue #364). External pins are held for the routine
  24h supply-chain quarantine (`VIBE_BUMP_QUARANTINE_HOURS`, Issue #441). Runs that Dependabot
  triggers are skipped, because GitHub gives them no Actions secrets to push the bump with.
- **Advisory detection** — [`deno-audit.yml`](.github/workflows/deno-audit.yml) runs `deno audit` on
  a weekly cron (and on demand via `workflow_dispatch`). This channel is _advisory-driven_: a clean
  audit produces nothing, so it does not re-introduce bump noise. Its `track` job keeps one open
  issue per known advisory and package in `deno.lock`, and closes it once the advisory no longer
  applies (Issues #573, #954). Advisory feeds do not cover JSR packages, so only npm packages can be
  found there.
- **Advisory-driven security updates** —
  [`deno-security-update.yml`](.github/workflows/deno-security-update.yml) is the out-of-band
  _remediation_ channel (Issue #601). It runs `deno audit` on a daily cron (and on demand) and, when
  an advisory is found, fast-tracks a patch through the existing `./bump-deps.sh` updater with
  `VIBE_BUMP_QUARANTINE_HOURS=0` — security fixes bypass the routine 24h quarantine because a
  disclosed advisory means the currently-pinned version _is_ the risk. The patch is pushed to a
  fresh `security/` branch and a PR is opened, independently of the PR-time bumper, so a CVE is
  patched without waiting for an unrelated PR to touch dependencies.

```mermaid
flowchart LR
    PR[PR opened to Develop] --> BUMP[deno-outdated.yml<br/>bump-deps.sh<br/>quarantine 24h]
    BUMP --> PINS[Pins refreshed on the PR]

    CRON[Weekly cron / manual] --> AUDIT[deno-audit.yml<br/>deno audit]
    AUDIT -->|advisory found| ISSUE[Open or update<br/>one issue per advisory]
    AUDIT -->|clean| QUIET[No issue — no noise]

    DAILY[Daily cron / manual] --> SEC[deno-security-update.yml<br/>deno audit]
    SEC -->|advisory found| FAST[bump-deps.sh<br/>quarantine 0h] --> SECPR[Open security PR to Develop]
    SEC -->|clean| QUIET2[No PR — no noise]

    style BUMP fill:#3498db,stroke:#333,color:#fff
    style AUDIT fill:#e67e22,stroke:#333,color:#fff
    style ISSUE fill:#e74c3c,stroke:#333,color:#fff
    style QUIET fill:#2ecc71,stroke:#333,color:#fff
    style SEC fill:#e67e22,stroke:#333,color:#fff
    style FAST fill:#9b59b6,stroke:#333,color:#fff
    style SECPR fill:#e74c3c,stroke:#333,color:#fff
    style QUIET2 fill:#2ecc71,stroke:#333,color:#fff
```

### Secrets never share a job with pull-request code

A job's steps share one runner environment. Anything a step appends to `$GITHUB_PATH` is prepended
to `PATH` for **every later step in the same job**, and `$GITHUB_PATH` is not on the runner's
blocked list. So a job that first executes pull-request-authored code and later hands a secret to a
step is exploitable: the PR can drop a shim named `git` (or `node`, which launches every `node20`
JavaScript action) onto `PATH` and have it run inside the secret-bearing step, reading the
credential straight out of that step's process environment. `persist-credentials: false` does not
help — the credential is never in the workspace to begin with.

Issue #747 removed the last two instances by splitting the secret-bearing step into its own job. A
fresh job means a fresh runner, so neither `$GITHUB_PATH` nor `$GITHUB_ENV` carries over, and the
payload crosses the boundary as an artefact — inert data rather than an environment:

```mermaid
flowchart LR
    subgraph OUT["deno-outdated.yml"]
        AB["auto-bump<br/>runs PR bump-deps.sh<br/>no secrets"]
        AB -->|artefact: deno.json + deno.lock| PB["push-bump<br/>checkout only, no PR code<br/>push App secrets"]
    end

    subgraph SU["deno-security-update.yml"]
        AU["security-update<br/>audits and runs bump-deps.sh<br/>no secrets"]
        AU -->|artefact: deno.json + deno.lock| OP["open-pull-request<br/>checkout only, runs nothing the update produced<br/>push App secrets"]
    end

    subgraph QC["quality.yml"]
        UT["unit-tests<br/>runs the PR's deno test suite<br/>no secrets"]
        UT -->|artefact: coverage.lcov| CU["coverage-upload<br/>checkout only, no PR code<br/>secrets.CODECOV_TOKEN"]
    end

    style AB fill:#e67e22,stroke:#333,color:#fff
    style UT fill:#e67e22,stroke:#333,color:#fff
    style AU fill:#e67e22,stroke:#333,color:#fff
    style OP fill:#2ecc71,stroke:#333,color:#fff
    style PB fill:#2ecc71,stroke:#333,color:#fff
    style CU fill:#2ecc71,stroke:#333,color:#fff
```

`workflow_secret_job_isolation_test.ts` enforces the invariant: no job in these three workflows may
contain both a step that executes workspace code (a local `./` composite action, `bump-deps.sh`,
`deno test`, a `run.sh`) and a step that references `secrets.`.

### Bot push credentials

No workflow pushes with a long-lived shared token, and none falls back to `GITHUB_TOKEN`, whose
pushes leave a pull request's checks waiting for approval or not started (#651). A workflow that has
something to push mints a short-lived GitHub App token for this repository only, from the
`ACTIONS_PUSH_APP_CLIENT_ID` and `ACTIONS_PUSH_APP_PRIVATE_KEY` secrets. The token expires within an
hour and is revoked when the job ends. Each run mints its own, so nothing needs renewing by hand.

| Workflow                                                                 | What it writes                                    | Token permissions                  | With no App                                                                                   |
| ------------------------------------------------------------------------ | ------------------------------------------------- | ---------------------------------- | --------------------------------------------------------------------------------------------- |
| [`deno-outdated.yml`](.github/workflows/deno-outdated.yml)               | The dependency bump, onto the pull request branch | `contents: write`                  | `push-bump` fails when a bump needs pushing; the required `auto-bump` check still reports     |
| [`deno-security-update.yml`](.github/workflows/deno-security-update.yml) | A `security/` branch and its pull request         | `contents`, `pull-requests`: write | `open-pull-request` fails when there is a patch; nothing is pushed                            |
| [`deno-pin-sync.yml`](.github/workflows/deno-pin-sync.yml)               | The Deno pin files, onto the pull request branch  | `contents: write`                  | Fails on a stale pin file (Dependabot runs only warn) or one it cannot read from NEAT-AI-core |

Without the App, `deno-pin-sync.yml` does not call NEAT-AI-core's reusable sync. It compares
`.deno-version` and `scripts/check-deno-pin.sh` with NEAT-AI-core `Develop` itself. If one is stale,
copy both files unchanged from there onto the branch.

The job that calls the reusable sync still grants it `contents: write` on `GITHUB_TOKEN`, because
the pinned core workflow asks for it.
[NEAT-AI-core#1161](https://github.com/stSoftwareAU/NEAT-AI-core/issues/1161) is open to remove that
need.

```mermaid
flowchart LR
    NEED{Something to push?} -->|no| DONE[Nothing minted]
    NEED -->|yes| SET{App secrets set?}
    SET -->|yes| MINT[Mint a token for<br/>this repository] --> PUSH[Push] --> CHECKS[Checks start]
    SET -->|no| FAIL[Nothing pushed<br/>job fails, except a Dependabot<br/>pin sync, which only warns]

    style DONE fill:#7f8c8d,stroke:#333,color:#fff
    style MINT fill:#3498db,stroke:#333,color:#fff
    style PUSH fill:#9b59b6,stroke:#333,color:#fff
    style CHECKS fill:#2ecc71,stroke:#333,color:#fff
    style FAIL fill:#e74c3c,stroke:#333,color:#fff
```

[`.github/workflow_credential_policy_test.ts`](.github/workflow_credential_policy_test.ts) holds
every workflow and local composite action to these rules, and
[`.github/bot_writer_steps_test.ts`](.github/bot_writer_steps_test.ts) runs the real step scripts
against fixtures.

**One-off setup by an organisation admin:**

1. Install the push App on this repository, with Contents and Pull requests set to read and write.
2. Store `ACTIONS_PUSH_APP_CLIENT_ID` and `ACTIONS_PUSH_APP_PRIVATE_KEY` as Actions secrets that
   this repository can see.

<details>
<summary>🧪 Running tests, lint, fmt, and benchmarks independently</summary>

```bash
# All unit tests
deno test --no-check --allow-read --allow-write --allow-env

# A single test file
deno test --no-check --allow-read --allow-write --allow-env crispr_injection/crispr_injection_test.ts

# Lint, format check, and type check
deno lint
deno fmt --check
deno check **/*.ts

# Benchmarks (run in isolation, not part of quality.sh)
deno bench --allow-read --allow-write --allow-env
deno bench --allow-read --allow-write --allow-env discovery_at_scale/
```

The formatter (configured in [`deno.json`](deno.json)) uses 2-space indentation, 100-character line
width, and double quotes. See [AGENTS.md](AGENTS.md) for the full testing philosophy and the
unit-tests-vs-benchmarks rules.

</details>

## Related Repositories

NEAT-AI is a family of repositories. The TypeScript library is what your program imports; the Rust
repositories do the heavy lifting, either inside NEAT-AI (compiled to WebAssembly or loaded as a
native library) or as separate command-line tools that improve a network after evolution has
finished. You only need the ones a given example uses: [👋 Start here](#-start-here) lists which.

### What your program imports

| Repository                                                           | What it is                                                                                                                 |
| -------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------- |
| [NEAT-AI](https://github.com/stSoftwareAU/NEAT-AI)                   | The library itself, published on [JSR](https://jsr.io/@stsoftware/neat-ai): creatures, evolution, scoring, saving/loading. |
| [NEAT-AI-Examples](https://github.com/stSoftwareAU/NEAT-AI-Examples) | This repository: worked examples and tutorials.                                                                            |

### Rust code that NEAT-AI runs for you

| Repository                                                                         | What it is                                                                                                                                                                                   |
| ---------------------------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| [NEAT-AI-core](https://github.com/stSoftwareAU/NEAT-AI-core)                       | Shared Rust code (activation, scoring, topology). It ships inside NEAT-AI as WebAssembly, so you never install it yourself.                                                                  |
| [NEAT-AI](https://github.com/stSoftwareAU/NEAT-AI)                                 | `libneat_ai`, NEAT-AI's own Rust library, which reads the options of evolution. JSR does not carry it, so it is built from a clone. **Required** to evolve, score a folder or run discovery. |
| [NEAT-AI-Backpropagation](https://github.com/stSoftwareAU/NEAT-AI-Backpropagation) | The gradient trainer. NEAT-AI loads it as a native library to fine-tune the weights of evolved networks. **Required** by the `evolveDir` examples.                                           |
| [NEAT-AI-scorer](https://github.com/stSoftwareAU/NEAT-AI-scorer)                   | `rust_scorer`, a fast native program that scores a whole population. Optional: without it NEAT-AI uses its built-in WebAssembly scorer.                                                      |
| [NEAT-AI-Discovery](https://github.com/stSoftwareAU/NEAT-AI-Discovery)             | A native library that studies how each neuron behaves on the training data and suggests structural changes. Used by Discovery at Scale.                                                      |

### Tools that improve a finished network

These are separate command-line programs. Each reads a saved creature (the JSON file that
`exportJSON()` produces) plus its training data, tries a change, and keeps the change only if the
scorer confirms the network got better or no worse.

| Repository                                                         | What it does                                                                                                                                      |
| ------------------------------------------------------------------ | ------------------------------------------------------------------------------------------------------------------------------------------------- |
| [NEAT-AI-Ockham](https://github.com/stSoftwareAU/NEAT-AI-Ockham)   | Removes neurons and synapses that are not pulling their weight ("Ockham's razor"). See the [✂️ Ockham Pruning](ockham_pruning/README.md) example. |
| [NEAT-AI-Lamarck](https://github.com/stSoftwareAU/NEAT-AI-Lamarck) | Studies how a champion behaves on the training data and tries small, informed variants of it.                                                     |
| [NEAT-AI-Forests](https://github.com/stSoftwareAU/NEAT-AI-Forests) | Looks for the mistakes a champion still makes and grafts tree-shaped `IF` corrections onto it.                                                    |
| [NEAT-AI-Rebase](https://github.com/stSoftwareAU/NEAT-AI-Rebase)   | Replays improvements found on an older champion onto a newer one.                                                                                 |

### Data and viewing

| Repository                                                           | What it is                                                                  |
| -------------------------------------------------------------------- | --------------------------------------------------------------------------- |
| [NEAT-AI-Refinery](https://github.com/stSoftwareAU/NEAT-AI-Refinery) | Samples and compresses large training corpora before evolution.             |
| [NEAT-AI-Snapshot](https://github.com/stSoftwareAU/NEAT-AI-Snapshot) | A known-good example snapshot, served over the web for the viewer to load.  |
| [NEAT-AI-Explore](https://github.com/stSoftwareAU/NEAT-AI-Explore)   | A browser viewer for a network snapshot: neurons, synapses and activations. |

### Dependency graph

```mermaid
graph TD
    Examples[NEAT-AI-Examples<br/>tutorials]
    Main[NEAT-AI<br/>TypeScript library on JSR<br/>plus its own Rust library]
    Core[NEAT-AI-core<br/>Rust, shipped as WASM]
    Backprop[NEAT-AI-Backpropagation<br/>Rust trainer, via FFI]
    Scorer[NEAT-AI-scorer<br/>rust_scorer program]
    Discovery[NEAT-AI-Discovery<br/>Rust, via FFI]
    Tools[Ockham · Lamarck · Forests · Rebase<br/>post-evolution tools]
    Refinery[NEAT-AI-Refinery<br/>corpus tool]
    Explore[NEAT-AI-Explore<br/>viewer]
    Snapshot[NEAT-AI-Snapshot<br/>example snapshot]

    Examples -->|imports| Main
    Main -->|bundles| Core
    Main -->|loads| Backprop
    Main -->|runs| Scorer
    Main -->|loads| Discovery
    Backprop --> Core
    Scorer --> Core
    Tools -->|verify with| Scorer
    Tools -->|read creatures saved by| Main
    Refinery -->|prepares data for| Main
    Explore -->|reads| Snapshot
```

### Cross-repository documentation audit

[`docs/neat_ai_feature_audit.md`](docs/neat_ai_feature_audit.md) cross-references every README in
this repository against upstream
[`NEAT-AI/COMPARISON.md`](https://github.com/stSoftwareAU/NEAT-AI/blob/Develop/COMPARISON.md). It is
the source of truth for which capabilities are demonstrated by which example, and which README
passages still need rewording so they no longer read as if NEAT-AI were "just textbook NEAT" (issue
[#184](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/184), parent
[#182](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/182)).

Its verdicts and its per-README register are re-checked against this repository by
`docs/neat_ai_feature_audit_test.ts`; rows whose follow-up has landed are marked **✅ Resolved**
with the superseded wording struck through. Quoted passages that are _not_ struck through are
verbatim snapshots as at the audit date — later rewrites may have reworded them, so re-read the
README before acting on a quote
([#790](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/790)).

## 🤝 Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for development setup, how to add new examples, coding
standards, and the pull request checklist.

## 📄 Licence

Apache Licence 2.0 — see [LICENSE](LICENSE).
