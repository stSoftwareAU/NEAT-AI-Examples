# 🧭 Event-Driven Evolution — Paradigm Split

> **Navigation page.** This doc summarises how the examples in this repository split between
> **supervised batch evolution** (`Judge::Data`, `Judge::Records`) and **reinforcement /
> event-driven evolution** (`Judge::Episodes`), and links each existing example to its category. The
> full API spec lives upstream — see
> [`stSoftwareAU/NEAT-AI` → `docs/event-driven-evolution.md`](https://github.com/stSoftwareAU/NEAT-AI/blob/Develop/docs/event-driven-evolution.md).
> Parent issue: [#230](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/230).

## 🗂️ Two paradigms

NEAT-AI runs the same evolutionary loop in two very different ways. Knowing which fits your problem
decides which `Judge` you hand to `evolve`.

| Example                                                     | Paradigm                        | API                 |
| ----------------------------------------------------------- | ------------------------------- | ------------------- |
| [`mnist_classification`](../mnist_classification/README.md) | 📊 Supervised batch             | `neat_ai::evolve`   |
| [`xor_classification`](../xor_classification/README.md)     | 📊 Supervised batch             | `neat_ai::evolve`   |
| [`stock_market`](../stock_market/README.md)                 | 📊 Supervised batch             | `neat_ai::evolve`   |
| [`cart_pole`](../cart_pole/README.md)                       | 🎮 Reinforcement / event-driven | `neat_ai::episodes` |
| [`mountain_car`](../mountain_car/README.md)                 | 🎮 Reinforcement / event-driven | `neat_ai::episodes` |
| [`snake_game`](../snake_game/README.md)                     | 🎮 Reinforcement / event-driven | `neat_ai::episodes` |
| [`maze_navigation`](../maze_navigation/README.md)           | 🎮 Reinforcement / event-driven | `neat_ai::episodes` |
| [`lunar_lander`](../lunar_lander/README.md)                 | 🎮 Reinforcement / event-driven | `neat_ai::episodes` |
| [`tsp_constructive`](../tsp_constructive/README.md)         | 🎮 Reinforcement / event-driven | `neat_ai::episodes` |
| [`tsp_two_opt`](../tsp_two_opt/README.md)                   | 🎮 Reinforcement / event-driven | `neat_ai::episodes` |

```mermaid
flowchart LR
    subgraph supervised ["📊 Supervised batch — Judge::Data"]
        direction TB
        S1["dataset on disk:<br/>(input, target) records"]
        S2["score(creature)<br/>= aggregate error<br/>over every record"]
        S3["select &amp; mutate"]
        S1 --> S2 --> S3 --> S2
    end

    subgraph eventDriven ["🎮 Event-driven — Judge::Episodes"]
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

- **Supervised batch (`Judge::Data`).** The dataset is a pre-generated, forward-only stream of
  `{input, target}` records sitting on disk as chunked little-endian Float32 (see
  [`docs/binary_training_stream.md`](binary_training_stream.md)). Every creature scores against the
  **same** records; the order is fixed and the inputs do not depend on the creature's previous
  outputs. Fitness is the aggregate error / accuracy over the corpus. Parallelism is trivial because
  each record is independent.

- **Reinforcement / event-driven (`Judge::Episodes`).** Fitness is a per-trajectory rollout against
  a stepping environment. The next observation is produced by `env.step(action)` and depends on the
  creature's previous output, so once two creatures diverge they see entirely different observation
  streams. There is no on-disk dataset to mmap — the "data" is the trajectory the creature itself
  induces. Fitness is the cumulative reward (or survival score) for the rollout.

Practical consequences:

- A supervised-batch loop cannot score an event-driven example, because the observations a cart-pole
  controller sees on tick `t+1` are determined by what it did on tick `t`. There is no fixed dataset
  to score against.
- An event-driven loop cannot use the fast path for a folder of records, because the trajectory
  cannot be pre-generated — the creature is part of the data-generating process.
- Both loops parallelise per-creature: each rollout (or each batch sweep) is independent, so workers
  scale linearly with the population size.

## 🚀 What episodes provide

This page is just the navigation entry point for Examples readers. The background lives upstream in
[`stSoftwareAU/NEAT-AI`'s `docs/event-driven-evolution.md`](https://github.com/stSoftwareAU/NEAT-AI/blob/Develop/docs/event-driven-evolution.md).

**One trait to implement.** The world of an example is a `neat_ai::episodes::Environment`:
`reset(seed, observation)` and `step(output, observation)`, with optional limits on the steps and
the time of an episode. `Judge::Episodes` hands it to the same `evolve` that learns from data, with
the same options and the same notes to the caller. Each creature's fitness is its mean return over
`episodesPerCreature` episodes, whose seeds change with every generation, and the return becomes
NEAT-AI's error as `error = max(0, -reward)`: shape the rewards so that a perfect episode returns
`0`, and `targetError` reads naturally. [`cart_pole`](../cart_pole/README.md) is the shortest
example.

**Progress comes at milestones.** With `statistics: true`, `evolve` sends
`Happening::EvolverlMilestone` at the generations 1, 2, 5, 10, 20, 50, 100 and so on, with the best
score and the size of its network. The examples draw them with
[`common/line_chart.rs`](../common/line_chart.rs). See
[#298](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/298) for why they don't draw every
generation.

## ✅ Migration status

**All five reinforcement / event-driven examples are migrated.** Each is a Rust program that calls
`evolve` with `Judge::Episodes`. The per-example hand-rolled generation loops are gone.

| Example                                                    | Migration issue                                                                       |
| ---------------------------------------------------------- | ------------------------------------------------------------------------------------- |
| [`cart_pole`](../cart_pole/cart_pole.rs)                   | [#236](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/236)                   |
| [`mountain_car`](../mountain_car/mountain_car.rs)          | [#290](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/290) (supersedes #237) |
| [`snake_game`](../snake_game/snake_game.rs)                | [#238](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/238)                   |
| [`maze_navigation`](../maze_navigation/maze_navigation.rs) | [#239](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/239)                   |
| [`lunar_lander`](../lunar_lander/lunar_lander.rs)          | [#292](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/292) (supersedes #240) |
