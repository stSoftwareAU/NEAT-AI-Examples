# 🎢 Cart-Pole — Balancing an Inverted Pendulum

> 🌱 **Generation 1 starts from random noise** — the initial population is built by NEAT-AI's
> uniform-random `Creature(4, 1)` constructor, with **no hand-crafted topology and no tuned weight
> init**. Structural mutation grows hidden neurons during evolution; the captured milestones show
> the controller climbing from population-mean noise to a network that balances every perturbed
> trial under wobble.

**Acronyms.** _NEAT_ = NeuroEvolution of Augmenting Topologies. _PRNG_ = pseudorandom number
generator.

`cart_pole.ts` evolves a NEAT-AI controller that balances an inverted pole on a moving cart — the
classic neuroevolution control benchmark. Both the simulator and the evolutionary loop run entirely
in pure TypeScript, with the only external dependency being NEAT-AI's `Creature.activate` to compute
each step's action.

> 🌬️ **Why a wobble disturbance?** Textbook cart-pole is famously trivial for random NEAT — issue
> [#158] reported there was no visible evolution because gen 1 / 10 / 100 snapshots were
> byte-identical at score 500 (the elite from gen 1 had already saturated the cap). Issue [#159]
> added an opt-in disturbance to the physics simulator and issue [#160] turned it on by default so
> the task is genuinely non-trivial: a deterministic per-step ±18 N kick fires with 30% probability,
> knocks the pole around, and forces evolution to actually do work to reach the threshold. The
> wobble seed is held constant per evaluation so reruns with the same seed produce identical
> artefacts.

[#158]: https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/158
[#159]: https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/159
[#160]: https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/160

![Champion run](../docs/screenshots/cart_pole.svg)

## 🔧 How It Works

```mermaid
flowchart LR
    PHYS["🧮 Pure-TS Cart-Pole Physics<br/>(physics.ts)"]
    WOBBLE["🌬️ Wobble Disturbance<br/>±18 N at 30% per step<br/>seeded PRNG"]
    INIT["🎲 Uniform-Random NEAT<br/>new Creature(4, 1)"]
    SCORE["📏 Mean Across 30 Perturbed Trials<br/>(capped at 500 steps each)"]
    SELECT["🏆 Truncation Selection<br/>top 50% are parents"]
    MUTATE["🧬 Mutate: weights · biases · add-neuron"]
    SOLVED{"Mean ≥ 480?<br/>(targetError = 0.04)"}
    CAP{"timeoutMinutes elapsed?<br/>(default 5 min)"}
    CHAMP["💾 Save champion.json"]
    RUN["▶️ Replay Champion"]
    SVG["🖼️ docs/screenshots/cart_pole.svg"]

    INIT --> SCORE
    PHYS --> SCORE
    WOBBLE --> PHYS
    SCORE --> SELECT
    SELECT --> MUTATE
    MUTATE --> SCORE
    SCORE --> SOLVED
    SOLVED -- yes --> CHAMP
    SOLVED -- no --> CAP
    CAP -- no --> SELECT
    CAP -- yes (give up) --> CHAMP
    CHAMP --> RUN
    RUN --> SVG

    style PHYS fill:#4a90d9,stroke:#333,color:#fff
    style WOBBLE fill:#9b59b6,stroke:#333,color:#fff
    style INIT fill:#f5a623,stroke:#333,color:#fff
    style SCORE fill:#f39c12,stroke:#333,color:#fff
    style SELECT fill:#e67e22,stroke:#333,color:#fff
    style MUTATE fill:#e74c3c,stroke:#333,color:#fff
    style CHAMP fill:#7ed321,stroke:#333,color:#fff
    style RUN fill:#bd10e0,stroke:#333,color:#fff
    style SVG fill:#50e3c2,stroke:#333,color:#fff
```

## 🎯 Inputs and Outputs

| Channel  | Type       | Symbol  | Meaning                                |
| -------- | ---------- | ------- | -------------------------------------- |
| Input 0  | observable | `x`     | Cart position along the track (metres) |
| Input 1  | observable | `v`     | Cart velocity (m/s)                    |
| Input 2  | observable | `theta` | Pole angle from vertical (radians)     |
| Input 3  | observable | `omega` | Pole angular velocity (rad/s)          |
| Output 0 | action     | —       | `>= 0` push right, otherwise push left |

The score is the **mean** number of timesteps the pole stays within ±12° and the cart stays within
±2.4 m across **thirty perturbed-start trials**, capped at 500 steps per trial. The task is "solved"
when the champion's mean reaches **480** (the `SOLVED_THRESHOLD`) — i.e. the controller balances on
average for at least 96% of the time across the thirty different starting states. Audit issue #220
replaced the old `maxGenerations` cap with the standard NEAT-AI stop conditions:

- **`targetError = 0.04`** — halt as soon as the champion's mean balance score reaches
  `MAX_STEPS * (1 - targetError) = 500 × 0.96 = 480`, exactly preserving the historical
  `SOLVED_THRESHOLD` semantics.
- **`timeoutMinutes = 5`** — wall-clock backstop. Whichever stop condition fires first wins.

## 🚀 Running the Example

```bash
# First run — random seed, writes creature + milestones + both charts.
./cart_pole/run.sh --fresh

# Subsequent runs — resume from the saved champion and append milestones.
./cart_pole/run.sh

# Override the wall-clock budget and / or early-stop target error.
./cart_pole/run.sh --timeout=10 --target-error=0.005
```

The runner forwards every flag to the underlying Deno program, which parses them via
`parseMultiRunFlags` from [`common/multi_run_state.ts`](../common/multi_run_state.ts):

| Flag                  | Default | Meaning                                                               |
| --------------------- | ------- | --------------------------------------------------------------------- |
| `--fresh`             | absent  | Wipe prior creature, milestones, and both chart SVGs before evolving. |
| `--timeout=<minutes>` | 5       | Wall-clock budget for this invocation, integer minutes ≥ 1.           |
| `--target-error=<v>`  | 0.04    | Stop as soon as the champion's normalised error falls below `v`.      |

Artefacts:

- `.synthetic-cart-pole/creatures/champion.json` – the fittest controller from this invocation
  (working-directory copy for ad-hoc inspection)
- `docs/screenshots/cart_pole.svg` – animated balance run of the champion
- [`docs/data/cart_pole/creature.json`](../docs/data/cart_pole/creature.json) – persisted champion
  that subsequent runs reload as the next seed
- [`docs/data/cart_pole/milestones.json`](../docs/data/cart_pole/milestones.json) – merged milestone
  history across every run, with both `runGen` and `cumulativeGen`
- [`docs/screenshots/cart_pole/milestones.svg`](../docs/screenshots/cart_pole/milestones.svg) –
  multi-run error-curve chart: error vs cumulative generation, with faint run-boundary guide lines
  (`renderMultiRunErrorChartSVG` from
  [`common/multi_run_error_chart.ts`](../common/multi_run_error_chart.ts))
- [`docs/screenshots/cart_pole/complexity.svg`](../docs/screenshots/cart_pole/complexity.svg) –
  multi-run complexity chart: neuron and synapse counts vs cumulative generation
  (`renderMultiRunComplexityChartSVG` from
  [`common/multi_run_complexity_chart.ts`](../common/multi_run_complexity_chart.ts))

## Evolution Progress (Multi-Run)

Per issue [#298](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/298) NEAT-AI surfaces only
milestone-cadence telemetry (`evolverl_milestone` events at generations
`1, 2, 5, 10, 20, 50, 100, 200, 500, 1000`, then powers of ten). The legacy per-generation evolution
strip, fitness chart, and topology chart have been replaced — and as of issue
[#321](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/321) the single-run milestone chart
itself (`docs/screenshots/cart_pole_milestones.svg`) is superseded by the multi-run chart pair
above. Each subsequent run reloads the saved champion via
[`common/multi_run_state.ts`](../common/multi_run_state.ts), evolves further, and appends fresh
milestones with a monotonically-increasing `cumulativeGen` — so the charts show one continuous noise
→ competent → polished arc across every run combined.

```mermaid
sequenceDiagram
    autonumber
    participant CLI as run.sh
    participant State as multi_run_state.ts
    participant Cart as cart_pole.ts
    participant Charts as multi_run_*_chart.ts
    CLI->>State: parseMultiRunFlags(argv)
    alt --fresh
        CLI->>State: wipeMultiRunState()
    end
    CLI->>State: loadMultiRunState()
    alt prior champion exists
        State-->>Cart: Creature.fromJSON(creatureExport)
    else first run
        State-->>Cart: new Creature(4, 1) — random noise
    end
    Cart->>Cart: Creature.evolveRL(adapter)
    Cart->>State: appendMultiRunRun({champion, milestones})
    State->>Charts: renderMultiRunErrorChartSVG()
    State->>Charts: renderMultiRunComplexityChartSVG()
    Charts-->>CLI: milestones.svg + complexity.svg
```

![Cart-Pole multi-run error chart — error vs cumulative generation across every run, with faint run-boundary guide lines](../docs/screenshots/cart_pole/milestones.svg)

![Cart-Pole multi-run complexity chart — best-creature neuron and synapse counts vs cumulative generation](../docs/screenshots/cart_pole/complexity.svg)

Re-run `./cart_pole/run.sh` (without `--fresh`) to extend both charts with a new run.

Generation 1 — the first milestone — is the **uniform-random NEAT population** straight from
`new Creature(4, 1)`: direct input → output connections with weights and biases drawn by the
library's RNG. Subsequent milestones (gens 10 / 100 / 1000) show the controller growing structure
and shifting weights into the balancing region of the search space; the final milestone meets the
threshold.

Every candidate is scored on **thirty different perturbed starting states** — each component of the
initial `(x, v, theta, omega)` vector is sampled uniformly from `[-0.1, +0.1]`, mirroring the OpenAI
Gym `CartPole-v1` reset behaviour. The score reported is the mean number of steps the pole stays
upright across all thirty trials, so a controller can only reach `SOLVED_THRESHOLD` by balancing for
nearly the full 500 steps from every one of the thirty launches. This stops a "lucky" linear policy
from claiming victory on the perfectly symmetric `(0, 0, 0, 0)` start (issue #143) — the chart shows
real generation-by-generation improvement as the search grinds out a controller that generalises.

Each of the thirty trials also runs under an **independent wobble pattern** — a deterministic
per-trial PRNG seed derived from the run-wide `disturbanceSeed` ensures every trial faces a
different stream of ±18 N kicks. A controller that survived one lucky wobble pattern still has to
handle 29 other patterns to reach `SOLVED_THRESHOLD`, so cart-pole is no longer trivially solved by
random NEAT (issue #160).

Thirty starts, not ten, is what makes the champion **generalise**. Scored on only ten, a champion
could reach the solved score by overfitting those ten starts and wobble patterns, then balance for
only about 280 of 500 steps on starts it had never seen. The unit tests check this by scoring the
champion on ten starts and wobble patterns that evolution never used.

## 🧠 Tacit Knowledge

A few things that are not obvious from the code alone:

- **No hand-crafted topology.** `cart_pole.ts` never hard-codes neurons or synapses. The initial
  population is built with `createSeededPopulation({ inputCount: 4, outputCount: 1, ... })` which
  delegates to `new Creature(4, 1)` for every member. Hidden neurons appear only when the add-neuron
  mutation operator splits an existing connection during evolution — structural mutation discovers
  them.
- **HARD_TANH output, threshold at zero.** The library's default output activation is `HARD_TANH`,
  ranging `[-1, 1]`. The natural action threshold is therefore `>= 0` (rather than the legacy
  `>= 0.5` that suited the previous LOGISTIC seed). The controller cannot "do nothing"; it must
  commit to push-left or push-right every step.
- **Wobble keeps random NEAT honest.** Without the wobble disturbance, cart-pole is so easy that
  even a uniform-random linear policy frequently solved it on gen 1 — issue #158 caught this when it
  noticed that the captured `snapshot-gen-1.json`, `snapshot-gen-10.json`, and
  `snapshot-gen-100.json` files were byte-identical at score 500. The default wobble (issue #160)
  applies a ±18 N kick to the cart at 30% per step, thirty different patterns across the thirty
  scoring trials. Random NEAT cannot survive thirty independent wobble streams, so gen-1 mean and
  best both sit well below the threshold and evolution genuinely has work to do.
- **Wobble is deterministic per evaluation.** The disturbance PRNG is reseeded on every
  `scoreController` call from a fixed `disturbanceSeed`, with a deterministic golden-ratio offset
  per trial. Two reruns of the example with the same seed produce byte-identical artefacts — the
  champion JSON, the snapshots, the SVGs.
- **Semi-implicit Euler matches OpenAI Gym.** `physics.step` updates velocity before position. This
  is the same scheme as `CartPole-v1`, so behaviour matches the textbook benchmark to floating-point
  precision.
- **Reproducibility.** The library's global RNG is reseeded at the start of each evolve call via
  `setRandomNumberGenerator(createSeededRng(seed))`, and our local PRNG
  (`common/deterministic_random.ts`) drives mutation. With a fixed seed the same champion is
  produced on every run.
- **`targetError` + `timeoutMinutes` stop conditions.** Audit issue #220 replaced the legacy
  `maxGenerations` cap with the standard NEAT-AI pair: evolution halts as soon as the champion's
  mean balance score reaches `MAX_STEPS * (1 - targetError)` (default `0.04` → 480 / 500) or the
  wall-clock backstop `timeoutMinutes` (default `5`) elapses. `evolveCartPoleController` returns
  `stopReason ∈ { "target", "timeout", "iterations" }` so callers can tell which guarantee fired.
  The `honours the timeoutMinutes wall-clock backstop` unit test exercises the backstop end-to-end.
- **Per-step `activate()` is retained.** Cart-pole is an interactive reinforcement learning
  environment — the agent observes a live simulator and acts at every timestep, so there is no
  pre-generated `.bin` training set to pass to the upstream NEAT-AI training loop. Audit issue #220
  explicitly preserves this choice; the only change is the stop-condition refactor described above.
- **Tie-breaking by structural complexity.** Once the score saturates at `MAX_STEPS`, sorting only
  by `score` would freeze the elite at whatever structure first hit the cap (the minimal linear seed
  is already enough to balance thirty wobble patterns). The sort breaks ties by preferring the
  creature with **more synapses**, so structurally-mutated children that _match_ the score-cap
  progressively replace the elite. This is the mechanism that makes the topology chart above show
  measurable growth.
- **No Python required.** Despite cart-pole being the canonical OpenAI Gym example, the simulator
  here is plain TypeScript so the whole project remains "Deno + JSR" with no extra runtime.

## 🧰 NEAT-AI Features Used

Cart-Pole is an evolution-from-noise agent demo, so the demonstrated capability is NEAT-AI's
evolutionary topology search driven by an episode-rollout fitness signal.

> 🔎 **Stripped-down operator subset.** This example deliberately exercises a narrow slice of
> NEAT-AI's full pipeline so the noise → competent story stays uncluttered. The production training
> pipeline (backpropagation, dropout, L1/L2 regularisation, K-fold, binary `.bin` data streams,
> distributed evolution, etc.) is intentionally **not** wired into this demo — see issue
> [#185](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/185) and the upstream
> production-pipeline notes in
> [`COMPARISON.md`](https://github.com/stSoftwareAU/NEAT-AI/blob/Develop/COMPARISON.md) for the
> wider feature set.

Features exercised (links go to upstream
[`COMPARISON.md`](https://github.com/stSoftwareAU/NEAT-AI/blob/Develop/COMPARISON.md)):

- **[Evolutionary Topology Search](https://github.com/stSoftwareAU/NEAT-AI/blob/Develop/COMPARISON.md#what-weve-implemented)**
  — structural mutation (add/remove neuron, add/remove synapse) co-evolved with weights and biases
  against the pole-balance fitness signal.
- **[Genetic Operators](https://github.com/stSoftwareAU/NEAT-AI/blob/Develop/COMPARISON.md#what-weve-implemented)**
  — weight and bias mutation paired with selection pressure on the episode-return fitness function.
