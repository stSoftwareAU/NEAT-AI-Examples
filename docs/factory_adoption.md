# 🏭 NEAT-AI Factory Adoption Across Examples

This page is the canonical decision record for tracking issue
[#517](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/517) — adopting the NEAT-AI
**creature factory** across the example suite.

> **Status as at 2026-08-11:** Group A is **complete** — all eight supervised examples seed from
> `Creature.forDataset(...)`. The open remainder is Group B (six Tier-0 `forProblem` swaps) and
> Group C (three `forDataset` migrations); no follow-up issues are filed for them yet.

The factory landed upstream in `@stsoftware/neat-ai@5.1.0`
([stSoftwareAU/NEAT-AI#2794](https://github.com/stSoftwareAU/NEAT-AI/issues/2794)) with the
output-activation / loss coupling
([stSoftwareAU/NEAT-AI#2793](https://github.com/stSoftwareAU/NEAT-AI/issues/2793)). It exposes two
entry points:

```ts
import { Creature } from "@stsoftware/neat-ai";

// Supervised — scans the first records of the training stream
const seed = Creature.forDataset(records, { cost: "BINARY_CROSS_ENTROPY" });

// RL / no dataset — Tier-0 only (cost → output activation + fan-in init)
const seed = Creature.forProblem({ inputs, outputs, cost: "MSE" });
```

The factory **only seeds the initial creature** — evolution (`evolveDir`, `evolveRL`) is unchanged.
The factory chooses topology, output activation, and weight-init scaling from problem-intrinsic
facts (observation count, output count, cost, and — for `forDataset` — a scan of the first training
records). It never copies architecture from a dataset-specific benchmark.

## ⚠️ Interaction with the no-warm-start policy

`AGENTS.md` requires every in-scope example to start evolution from **uniform-random noise**.
Adopting the factory deliberately departs from that policy: the factory chooses a topology and
weight-init scaling from problem-intrinsic facts before evolution begins, instead of a bare
`new Creature(input, output)` with zero hidden neurons.

This departure is **milestone-sanctioned under this tracking issue** — smoke-testing the factory's
seed output _is_ the demonstration. Per the merged XOR adoption
([#520](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/520)), every factory adoption PR
must call out the deliberate departure in its summary. Seed weights and biases remain random; only
the topology and scaling are factory-derived, and all structural growth beyond the seed still comes
from the unchanged mutation operators.

## 📋 Adoption status

### Group A — Supervised / dataset-driven (full `forDataset`)

These examples train on a labelled dataset (CSV, `.bin`, or in-memory truth table) and can use the
full data-scanning factory.

| Example                | Status      | Issue                                                               | Notes                                                                                                                                                                                                               |
| ---------------------- | ----------- | ------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `mnist_classification` | ✅ Migrated | [#518](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/518) | `Creature.forDataset(records, { cost: "CROSS_ENTROPY" })` — dropped hardcoded `[128, 64]` hidden seed.                                                                                                              |
| `stock_market`         | ✅ Migrated | [#519](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/519) | Regression seed — `IDENTITY` output activation, target-mean bias warm-start.                                                                                                                                        |
| `xor_classification`   | ✅ Migrated | [#520](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/520) | The first network of the first run (Rust: `Creature::for_dataset`) — `BINARY_CROSS_ENTROPY` → `LOGISTIC` output + small hidden layer.                                                                               |
| `adaptive_mutation`    | ✅ Migrated | [#533](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/533) | 4-bit even-parity classifier (4 → 1, binary; Rust: `Creature::for_dataset`) — `BINARY_CROSS_ENTROPY` → `LOGISTIC` output + factory hidden layer.                                                                    |
| `evolution_showcase`   | ✅ Migrated | [#534](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/534) | A long run, in Rust — `Creature::for_dataset` with the cost `MSE`: `IDENTITY` output coupled to the regression cost, target-mean bias warm-start + factory hidden layer.                                            |
| `discovery_at_scale`   | ✅ Migrated | [#535](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/535) | The first networks (Rust: `Creature::for_dataset`) — `BINARY_CROSS_ENTROPY` → `LOGISTIC` outputs (match the teachers' `(0, 1)` answers) + factory hidden layer.                                                     |
| `memetic_evolution`    | ✅ Migrated | [#536](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/536) | Seed of the evolution step (Rust: `Creature::for_dataset`) — `BINARY_CROSS_ENTROPY` → `LOGISTIC` output (matches the teacher's `(0, 1)` answers) + factory hidden layer. The two searches by hand are out of scope. |
| `crossover`            | ✅ Migrated | [#537](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/537) | Seed of the evolution step (Rust: `Creature::for_dataset`) — `BINARY_CROSS_ENTROPY` → `LOGISTIC` output (matches the teacher's `(0, 1)` answers) + factory hidden layer. The parents, made by hand, stay exempt.    |

### Group B — RL / control (Tier-0 `forProblem` only, no data scan)

These examples play (`Creature.evolveRL()`, or `Judge::Episodes` in Rust) in an environment, not a
labelled dataset. The data-scan path does not apply; only the Tier-0 factory (`Creature.forProblem`)
— which still couples output activation to the cost and applies fan-in weight init — is available.

| Example            | Seed today                                                                                                     | Decision                                                                                                                                                                                                                                                               |
| ------------------ | -------------------------------------------------------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `cart_pole`        | Rust: `Creature::new(4, 1, …)`                                                                                 | **No change.** Random weights and no hidden neurons are the example's point, and seven generations are enough.                                                                                                                                                         |
| `lunar_lander`     | `new Creature(INPUT_COUNT, OUTPUT_COUNT)`                                                                      | **Tier-0 candidate.** Bare seed; clean swap.                                                                                                                                                                                                                           |
| `mountain_car`     | Rust: `Creature::new(2, 3, …)`                                                                                 | **No change.** Random weights and no hidden neurons are the example's point, and thirteen generations are enough.                                                                                                                                                      |
| `snake_game`       | Rust: `Creature::new(5, 3, …)`                                                                                 | **No change.** Random weights and no hidden neurons are the example's point: what the network sees makes it learn fast.                                                                                                                                                |
| `maze_navigation`  | `new Creature(INPUT_COUNT, OUTPUT_COUNT)`                                                                      | **Tier-0 candidate.** Bare seed; clean swap.                                                                                                                                                                                                                           |
| `tsp_constructive` | `new Creature(INPUT_COUNT, OUTPUT_COUNT)`                                                                      | **Tier-0 candidate.** Bare seed; clean swap.                                                                                                                                                                                                                           |
| `tsp_two_opt`      | `new Creature(INPUT_COUNT, OUTPUT_COUNT, { layers: [{count:16,squash:"TANH"},{count:12,squash:"LOGISTIC"}] })` | **Out of scope (revisit).** The example deliberately hand-picks a two-layer 16/12 `TANH+LOGISTIC` stack as part of the demo. Tier-0 would discard that hand-tuning. Defer until the owner decides whether to keep the hand-layered seed or accept the topology change. |

**Group B summary:** `cart_pole`, `mountain_car` and `snake_game` are in Rust and stay as they are.
Of the others, all but `tsp_two_opt` are eligible for Tier-0 `Creature.forProblem(...)`. Migrations
are not blocking the tracking issue acceptance criteria. Group A is complete, so these three Tier-0
swaps are one half of the open remainder; they are picked up per-example and no follow-up issues are
filed for them yet.

### Group C — Mechanic demos

`AGENTS.md` classifies these as **exempt** from the no-warm-start policy because hand-crafted state
is the entire point of the demo. In every case, though, the hand-crafted state lives **outside the
NEAT seed** (a reference creature, a spliced gene, an evolved champion, an analytical sampler), and
the NEAT seed itself is still a bare `new Creature(input, output)` feeding an `evolveDir` over a
labelled `.bin` dataset. The seed is therefore eligible for `Creature.forDataset(records, { cost })`
without breaking the demo's exempt rationale.

| Example              | Seed today                      | What is hand-crafted (per `AGENTS.md`)                                                              | Decision                                                                                                            |
| -------------------- | ------------------------------- | --------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| `discovery`          | `Creature::new(4, 1, …)` (Rust) | Reference creature that labels the training set.                                                    | **`forDataset` candidate.** Seed is downstream of the hand-crafted reference; safe to migrate.                      |
| `crispr_injection`   | `Creature::for_dataset` (Rust)  | The DNA that NEAT-AI puts into copies of its best network.                                          | ✅ Migrated with the move to Rust (#933).                                                                           |
| `intelligent_design` | `Creature::new(4, 1, …)` (Rust) | The squash-improvement scan run on the evolved champion.                                            | **`forDataset` candidate.** Hand-crafted state is downstream of the NEAT seed.                                      |
| `neuron_pruning`     | `Creature::with_layers` (Rust)  | A reference network that labels the training set, and a first network that is too large on purpose. | **Stays as it is.** The factory makes a network that suits the data, and this demo needs one with neurons to spare. |
| `synthetic_synapse`  | `Creature::with_layers` (Rust)  | A network that labels the training set, and ten networks that lack synapses on purpose.             | **Out of scope.** It trains, and has no evolution to seed.                                                          |
| `mcmc_acceptance`    | `Creature::new(3, 1, …)` (Rust) | The walk of its first step (runs outside any NEAT-AI loop).                                         | **`forDataset` candidate for the evolution step only.** The walk is out-of-scope for the factory.                   |

**Group C summary:** `crispr_injection` uses the factory, `neuron_pruning` needs a larger first
network than the factory makes, `synthetic_synapse` has no evolution, and the other three NEAT seeds
are `forDataset` candidates. The hand-crafted state each demo protects lives outside the seed in
every case, so adopting the data-derived factory does not break the exemption listed in `AGENTS.md`.
Group A is complete, so these three `forDataset` migrations are the other half of the open
remainder; they will be opened as per-example issues, none of which are filed yet.

## 🗺️ Adoption flow

```mermaid
flowchart LR
    BLOCK["🔒 Blocked on<br/>NEAT-AI #2793 + #2794"] --> SHIP["✅ Shipped in<br/>@stsoftware/neat-ai 5.1.0"]
    SHIP --> A["🅰️ Group A<br/>Supervised — forDataset"]
    SHIP --> B["🅱️ Group B<br/>RL/control — forProblem (Tier-0)"]
    SHIP --> C["🅲 Group C<br/>Mechanic demos — forDataset"]

    A --> A_DONE["✅ Group A complete<br/>MNIST · Stock · XOR · adaptive_mutation · discovery_at_scale · memetic_evolution · crossover · evolution_showcase<br/>(merged into milestone/factory)"]

    B --> B_TIER0["3 × Tier-0 swap<br/>(lunar_lander,<br/>maze_navigation, tsp_constructive)"]
    B --> B_DEFER["tsp_two_opt<br/>(hand-tuned 16/12 layers —<br/>revisit)"]

    C --> C_FORDATASET["3 × forDataset<br/>(seed is downstream of<br/>the demo's hand-crafted state)"]

    style BLOCK fill:#9c3030,stroke:#333,color:#fff
    style SHIP fill:#3c763d,stroke:#333,color:#fff
    style A_DONE fill:#3c763d,stroke:#333,color:#fff
    style B_TIER0 fill:#d9a300,stroke:#333,color:#000
    style B_DEFER fill:#9b59b6,stroke:#333,color:#fff
    style C_FORDATASET fill:#d9a300,stroke:#333,color:#000
```

## 🔗 Cross-references

- Tracking issue: [#517](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/517)
- Upstream factory: [stSoftwareAU/NEAT-AI#2794](https://github.com/stSoftwareAU/NEAT-AI/issues/2794)
- Upstream output/loss coupling:
  [stSoftwareAU/NEAT-AI#2793](https://github.com/stSoftwareAU/NEAT-AI/issues/2793)
- No-warm-start policy:
  [`AGENTS.md`](../AGENTS.md#-no-warm-starts--evolution-must-start-from-random-noise)
