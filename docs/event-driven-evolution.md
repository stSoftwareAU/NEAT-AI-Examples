# 🧭 Event-Driven Evolution — Paradigm Split

> **Navigation page.** This doc summarises how the examples in this repository split between
> **supervised batch evolution** (`Creature.evolveDir()`-style) and **reinforcement / event-driven
> evolution** (`Creature.evolveRL()`-style), and links each existing example to its category. The
> full API spec lives upstream — see
> [`stSoftwareAU/NEAT-AI` → `docs/event-driven-evolution.md`](https://github.com/stSoftwareAU/NEAT-AI/blob/Develop/docs/event-driven-evolution.md).
> Parent issue: [#230](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/230).

## 🗂️ Two paradigms

NEAT-AI runs the same evolutionary loop in two very different ways. Knowing which fits your problem
is the difference between calling `evolveDir()` and calling `evolveRL()`.

| Example                                                     | Paradigm                        | API                                        |
| ----------------------------------------------------------- | ------------------------------- | ------------------------------------------ |
| [`mnist_classification`](../mnist_classification/README.md) | 📊 Supervised batch             | `Creature.evolveDir()` / `evolveDataSet()` |
| [`xor_classification`](../xor_classification/README.md)     | 📊 Supervised batch             | `neat_ai::evolve` (Rust)                   |
| [`stock_market`](../stock_market/README.md)                 | 📊 Supervised batch             | `Creature.evolveDir()` / `evolveDataSet()` |
| [`cart_pole`](../cart_pole/README.md)                       | 🎮 Reinforcement / event-driven | `neat_ai::episodes` (Rust)                 |
| [`mountain_car`](../mountain_car/README.md)                 | 🎮 Reinforcement / event-driven | `neat_ai::episodes` (Rust)                 |
| [`snake_game`](../snake_game/README.md)                     | 🎮 Reinforcement / event-driven | `neat_ai::episodes` (Rust)                 |
| [`maze_navigation`](../maze_navigation/README.md)           | 🎮 Reinforcement / event-driven | `neat_ai::episodes` (Rust)                 |
| [`lunar_lander`](../lunar_lander/README.md)                 | 🎮 Reinforcement / event-driven | `neat_ai::episodes` (Rust)                 |
| [`tsp_constructive`](../tsp_constructive/README.md)         | 🎮 Reinforcement / event-driven | `neat_ai::episodes` (Rust)                 |
| [`tsp_two_opt`](../tsp_two_opt/README.md)                   | 🎮 Reinforcement / event-driven | `Creature.evolveRL()`                      |

```mermaid
flowchart LR
    subgraph supervised ["📊 Supervised batch — evolveDir()"]
        direction TB
        S1["dataset on disk:<br/>(input, target) records"]
        S2["score(creature)<br/>= aggregate error<br/>over every record"]
        S3["select &amp; mutate"]
        S1 --> S2 --> S3 --> S2
    end

    subgraph eventDriven ["🎮 Event-driven — evolveRL()"]
        direction TB
        E1["env: starting observation"]
        E2["activate(observation)<br/>→ action"]
        E3["env.step(action)<br/>→ next observation, reward"]
        E4["fitness =<br/>cumulative reward"]
        E5["select &amp; mutate"]
        E1 --> E2 --> E3 --> E2
        E3 --> E4 --> E5 --> E1
    end

    style supervised fill:#fff3cd,stroke:#f5a623,color:#333
    style eventDriven fill:#d4edda,stroke:#28a745,color:#333
```

## 🔬 Why the split matters

The two paradigms cannot share a scoring loop because they make incompatible assumptions about how
fitness is measured.

- **Supervised batch (`evolveDir()`).** The dataset is a pre-generated, forward-only stream of
  `{input, target}` records sitting on disk as chunked little-endian Float32 (see
  [`docs/binary_training_stream.md`](binary_training_stream.md)). Every creature scores against the
  **same** records; the order is fixed and the inputs do not depend on the creature's previous
  outputs. Fitness is the aggregate error / accuracy over the corpus. Parallelism is trivial because
  each record is independent.

- **Reinforcement / event-driven (`evolveRL()`).** Fitness is a per-trajectory rollout against a
  stepping environment. The next observation is produced by `env.step(action)` and depends on the
  creature's previous output, so once two creatures diverge they see entirely different observation
  streams. There is no on-disk dataset to mmap — the "data" is the trajectory the creature itself
  induces. Fitness is the cumulative reward (or survival score) for the rollout.

Practical consequences:

- A supervised-batch loop cannot score an event-driven example, because the observations a cart-pole
  controller sees on tick `t+1` are determined by what it did on tick `t`. There is no fixed dataset
  to score against.
- An event-driven loop cannot exploit `evolveDir()`'s binary-stream fast path, because the
  trajectory cannot be pre-generated — the creature is part of the data-generating process.
- Both loops parallelise per-creature: each rollout (or each batch sweep) is independent, so workers
  scale linearly with the population size.

## 🚀 What `evolveRL()` provides

This page is just the navigation entry point for Examples readers. The full API spec — argument
shape, termination guards, exception contracts, and worked examples — lives upstream in
[`stSoftwareAU/NEAT-AI`'s `docs/event-driven-evolution.md`](https://github.com/stSoftwareAU/NEAT-AI/blob/Develop/docs/event-driven-evolution.md).
Read that doc when you are writing a new event-driven example against the first-class API.

**One adapter contract.** `evolveRL()` takes a class-shaped `EpisodeAdapter` subclass —
`reset(rngSeed)`, `step(state, action)`, `observationLength` and `decodeAction(output, state)`, with
optional `maxSteps()` / `wallClockMs()` caps — and drives the same `Neat` outer loop as
`evolveDir()` with an episodic scorer, so the stop conditions and lifecycle events match. Each
creature's fitness is its mean episode return over `episodesPerCreature` rollouts against a seed set
that rotates per generation, and the return maps onto NEAT-AI's non-negative error as
`error = max(0, -reward)`: shape rewards so a perfect episode returns `0` and `targetError` reads
naturally (`cart_pole` and `tsp_two_opt` both normalise the error into `[0, 1]`). It is the one
event-driven API of the TypeScript package.

**In Rust** the adapter is a `neat_ai::episodes::Environment`: `reset(seed, observation)` and
`step(output, observation)`, with the same optional caps. `Judge::Episodes` hands it to the same
`evolve` that learns from data, with the same options. See [`cart_pole`](../cart_pole/README.md).

**Telemetry is milestone-only.** With `statistics: true`, `evolveRL()` emits an `evolverl_milestone`
event at each milestone generation (1, 2, 5, 10, 20, 50, 100, … then powers of ten) carrying the
best score and topology stats for that milestone, and returns the same milestone sequence as
`milestones` on the run summary. There is no per-generation hook — the examples in Rust read them
from `Happening::EvolverlMilestone`, and draw them with
[`common/line_chart.rs`](../common/line_chart.rs). See
[#298](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/298) for the canonical decision
record on why every-generation telemetry was retired in favour of milestone-only.

## ✅ Migration status

**All five reinforcement / event-driven examples are migrated.** Each drives `Creature.evolveRL()`,
or in Rust `evolve` with `Judge::Episodes`, with milestone-only telemetry (`evolverl_milestone`
events plus the milestone sequence returned by the call); see
[#298](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/298) for the decision record. The
per-example hand-rolled generation loops are gone.

| Example                                                    | Migration issue                                                                       |
| ---------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| [`cart_pole`](../cart_pole/cart_pole.rs)                   | [#236](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/236)                   |
| [`mountain_car`](../mountain_car/mountain_car.rs)          | [#290](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/290) (supersedes #237) |
| [`snake_game`](../snake_game/snake_game.rs)                | [#238](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/238)                   |
| [`maze_navigation`](../maze_navigation/maze_navigation.rs) | [#239](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/239)                   |
| [`lunar_lander`](../lunar_lander/lunar_lander.rs)          | [#292](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/292) (supersedes #240) |
