# Changelog

All notable changes to this project are documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/). This repository is
a suite of worked examples rather than a published package, so it carries no version tags — notable
changes land under `[Unreleased]` and stay there. Each entry cites the issue that drove it, so the
full rationale is one click away.

## [Unreleased]

### Added

- `cargo-upgrade.yml` opens a weekly pull request that moves NEAT-AI and the other crates to newer
  versions, `cargo-audit.yml` looks for known problems in the locked crates, and
  `cargo-advisory-tracking.yml` keeps an issue for each (#934).
- `checks/`, a small crate that checks the documents, scripts and workflows in Rust. Run it with
  `cargo test --package neat-ai-examples-checks` (#934).
- A `track` job in `deno-audit.yml` that keeps one open issue per known advisory in `deno.lock` and
  closes it once the advisory no longer applies (#954).
- The jobs that hold a secret or a write token in `quality.yml`, `deno-security-update.yml` and
  `deno-audit.yml` first bring the runner's Ubuntu packages up to their security fixes (#955).
- `getting_started/` is a Rust program, the first of the examples to move. Run it with
  `cargo run --release --example getting_started`. It needs only Rust and this repository; its
  `run.sh` is gone (#931).
- `ockham_pruning/` is a Rust program. Run it with `cargo run --release --example ockham_pruning`.
  It calls NEAT-AI-Ockham as a library, so it no longer needs clones of NEAT-AI-Ockham and
  NEAT-AI-scorer, and its `run.sh` is gone (#933).
- `intelligent_design/` is a Rust program. Run it with
  `cargo run --release --example intelligent_design`. It writes its chart to its own working folder,
  so a run no longer changes a file that git tracks, and its `run.sh` is gone (#933).
- `evolution_showcase/` is a Rust program. Run it with
  `cargo run --release --example evolution_showcase`. It reaches its target error in about half a
  minute, where the TypeScript took more than six, and its `run.sh` is gone (#933).
- `discovery/` is a Rust program. Run it with `cargo run --release --example discovery`. It compares
  the structure that evolution finds with the one behind the data, and its `run.sh` is gone (#933).
- `crossover/` is a Rust program. Run it with `cargo run --release --example crossover`. It breeds
  with NEAT-AI's own crossover, where the TypeScript had one of its own, and its `run.sh` is gone
  (#933).
- `mcmc_acceptance/` is a Rust program. Run it with `cargo run --release --example mcmc_acceptance`.
  Its evolution now turns NEAT-AI's `mcmc` option on, which the TypeScript never did, and its
  `run.sh` is gone (#933).
- `memetic_evolution/` is a Rust program. Run it with
  `cargo run --release --example memetic_evolution`. It now shows NEAT-AI's own memory of what made
  a network better, by itself and in a run, and its `run.sh` is gone (#933).
- `crispr_injection/` is a Rust program. Run it with
  `cargo run --release --example crispr_injection`. It now uses NEAT-AI's own way to put DNA into a
  run, and compares runs with a good idea, a wrong one and none. Its `run.sh` is gone (#933).
- `neuron_pruning/` is a Rust program. Run it with `cargo run --release --example neuron_pruning`.
  It now prunes the network that it evolved, and compares three ways to make up for a lost neuron.
  Its `run.sh` is gone (#933).
- `adaptive_mutation/` is a Rust program. Run it with
  `cargo run --release --example adaptive_mutation`. It now measures NEAT-AI's own rule in place of
  drawing a formula, and compares runs in which the rule starts at different sizes. Its `run.sh` is
  gone (#933).
- `synthetic_synapse/` is a Rust program. Run it with
  `cargo run --release --example synthetic_synapse`. It now uses NEAT-AI's own trainer to try the
  synapses that a network lacks, and compares ten networks with and without it. Its `run.sh` is gone
  (#933).
- `discovery_at_scale/` is a Rust program. Run it with
  `cargo run --release --example discovery_at_scale`. It now copies six networks of growing size in
  place of one, and shows how much smaller its own are and where 500 generations stop being enough.
  Its `run.sh` is gone (#933).
- `cart_pole/` is a Rust program. Run it with `cargo run --release --example cart_pole`. It reaches
  its target in less than a second, where the saved runs of the TypeScript had not in 30,000
  generations, and then plays a thousand new episodes. Every run starts afresh, all its files are in
  its own working folder, and its `run.sh` is gone, with the `--fresh`, `--timeout` and
  `--target-error` flags (#933).
- `mountain_car/` is a Rust program. Run it with `cargo run --release --example mountain_car`. The
  networks that lose now hear how high they got, where the TypeScript told them only that they had
  lost. Every run starts afresh, all its files are in its own working folder, and its `run.sh` is
  gone, with the `--fresh`, `--timeout` and `--target-error` flags (#933).
- `snake_game/` is a Rust program. Run it with `cargo run --release --example snake_game`. The
  network sees the board from the snake's own head, where the TypeScript gave it the food and the
  directions as on a map. Every run starts afresh, all its files are in its own working folder, and
  its `run.sh` is gone, with the `--fresh`, `--timeout` and `--target-error` flags (#933).
- `maze_navigation/` is a Rust program. Run it with `cargo run --release --example maze_navigation`.
  One network learns in one maze and one in thirty, and both are checked in a thousand new ones,
  where the TypeScript knew a single corridor. Every run starts afresh, all its files are in its own
  working folder, and its `run.sh` is gone, with the `--fresh`, `--timeout` and `--target-error`
  flags (#933).
- `lunar_lander/` is a Rust program. Run it with `cargo run --release --example lunar_lander`. It
  evolves from one random network and from the best sixty of a thousand, and lands 988 of 1000 new
  flights, where the TypeScript landed 18 of 200. The fuel, which could never run out, is gone from
  the game. Every run starts afresh, all its files are in its own working folder, and its `run.sh`
  is gone, with the `--fresh`, `--timeout` and `--target-error` flags (#933).
- `tsp_constructive/` is a Rust program. Run it with
  `cargo run --release --example tsp_constructive`. The network judges one city at a time and learns
  on small random maps, where the TypeScript chose between the five nearest cities and learned each
  map by heart. Its tours through Burma and Ulysses, which it never saw, are shorter than those
  were. Every run starts afresh, all its files are in its own working folder, and its `run.sh` is
  gone, with the `--fresh`, `--timeout`, `--target-error` and `--instance` flags (#933).
- `tsp_two_opt/` is a Rust program. Run it with `cargo run --release --example tsp_two_opt`. The
  network learns on small random maps when a search may accept a longer tour, where the TypeScript
  learned each map by heart and had no say in that. Its tour of a circuit board with 442 holes,
  which it never saw, is 4% longer than the shortest one. Every run starts afresh, all its files are
  in its own working folder, and its `run.sh` is gone, with all its flags (#933).
- `stock_market/` is a Rust program. Run it with `cargo run --release --example stock_market`. It
  now asks whether its good result means anything: the prices are averages of each month, and the
  same network is right almost as often about averages of a market that only chance moves. The
  prices are in the repository, so it downloads nothing. Every run starts afresh, all its files are
  in its own working folder, and its `run.sh` is gone, with its flags and its saved network (#933).
- `mnist_classification/` is a Rust program. Run it with
  `cargo run --release --example mnist_classification`. It teaches the same network to read
  handwritten digits twice, by evolution alone for a minute and by training alone, and compares
  them: about a third of new digits against about 90%. Every run starts afresh, all its files are in
  its own working folder, and its `run.sh` is gone, with the campaign scripts, all their flags and
  the saved network (#933).
- `xor_classification/` is a Rust program. Run it with
  `cargo run --release --example xor_classification`. Every run carries on from the last one and
  makes the error at least ten times smaller, all its files are in its own working folder, and its
  `run.sh` is gone, with the `--fresh`, `--timeout` and `--target-error` flags (#933).
- `common/` has its first code in Rust, which the examples share: `run_chart.rs`, the chart that
  sums up an evolution, `line_chart.rs`, a chart of lines, `by_hand.rs`, which makes a network from
  tables of neurons and synapses, and `training_data.rs`, which writes the data that such a network
  answers and makes a first network for it (#933).
- A Cargo workspace pinned to a NEAT-AI release, and a CI job in `quality.yml` that checks, tests
  and runs the Rust examples (#931).
- `common/ensure_neat_ai_library.sh` — every runner now finds or builds NEAT-AI's own Rust library,
  `libneat_ai`, and stops with instructions when it is missing (#944).
- A CI job in `quality.yml` that builds `libneat_ai` once, from the NEAT-AI release `deno.json`
  names (#944).
- **The Deno pin is refreshed from NEAT-AI-core on every PR (NEAT-AI-core#1059).**
  `.github/workflows/deno-pin-sync.yml` calls core's reusable Deno pin sync workflow, which copies
  `.deno-version` and `scripts/check-deno-pin.sh` from core `Develop`, commits any change onto the
  PR branch and runs the checker. It passes only the three push secrets that workflow declares.
  (#915)

- `getting_started/` — a beginner's first program (XOR with `evolveDataSet`, ask, save and reload)
  with a step-by-step README, and a "Start here" section plus a NEAT-AI family map in the main
  README (#906).
- `ockham_pruning/` — evolve a parity network, then trim it with the NEAT-AI-Ockham Rust tool and
  compare before and after (#906).
- `common/ensure_neat_ai_backpropagation.sh` — every runner now finds or builds NEAT-AI's Rust
  training library and stops with instructions when it is missing, because NEAT-AI 8 trains only in
  Rust (#906).
- `CHANGELOG.md` — a single chronological record of notable changes, replacing archaeology across
  issue threads and `AGENTS.md` exception notes (#721).

### Changed

- The unit tests of the pull request check need Deno only. The jobs that built NEAT-AI-scorer,
  NEAT-AI-Backpropagation and NEAT-AI's own library for them are gone (#933).
- `README.md`, `CONTRIBUTING.md` and `AGENTS.md` say how to run, write and test an example in Rust
  (#933).
- `@stsoftware/neat-ai` is pinned to `9.1.154`, which needs its Rust library `libneat_ai` to evolve,
  score a folder or run discovery (#944).
- **The dependency bump is pushed by NEAT-AI-core's shared action (NEAT-AI-core#1105).**
  `deno-outdated.yml` hands its two files to `bot-push`, pinned to a commit. It rebases onto a
  branch that moved on while the job ran, and a refused push fails the job. (#940)
- **The secret scan runs NEAT-AI-core's shared scan (NEAT-AI-core#1116).** The one gitleaks version
  the family runs lives in core's action, and later versions arrive as Dependabot bumps of it. A
  scan that cannot see the pull request's commits fails. (#945)
- **The Semgrep check runs NEAT-AI-core's shared scan (NEAT-AI-core#1106).** Semgrep moves from
  1.163.0 to the family's 1.175.0, which one shared action now holds. Later versions arrive as
  Dependabot bumps of that action. It now scans the whole repository, so five charts that each had
  their own copy of the text escaping use the one in `common/svg_text.ts`. (#939)
- **CI builds the Rust training library once per pull request.** The `examples` job in
  `.github/workflows/quality.yml` now downloads the library that `training-library` already built
  for `unit-tests`, instead of checking out NEAT-AI-Backpropagation and building it again. (#921)

- **One shared changed-path job.** The seven workflows that skip work on a docs-only pull request
  call `.github/workflows/detect-changes.yml` instead of each repeating its checkout and classifier
  steps. Their gates read `needs.changes.outputs.changed`. (#924)

- **Dependabot moves the Markdown lint pin to each core release (NEAT-AI-core#1081).** The new
  `.github/dependabot.yml` runs the `github-actions` updater weekly, allowed only NEAT-AI-core, with
  no cooldown for `stSoftwareAU` modules (NEAT-AI-Backpropagation#261). The pin's trailing comment
  now names the core release the SHA is (`v0.47.15`), so Dependabot rewrites the SHA and the comment
  together instead of someone editing them by hand. (#917)

- **Markdown lint runs NEAT-AI-core's shared action (NEAT-AI-core#1079).** The `markdownlint` job in
  `.github/workflows/markdown-lint.yml` keeps its own `pr_head_ref` checkout and calls
  `stSoftwareAU/NEAT-AI-core/.github/actions/markdown-lint`, pinned to a core commit SHA like every
  other action, with the action's checkout off. The action sets up an exact patched Node and runs
  the family's pinned markdownlint-cli2 with `--ignore-scripts`; the `**/*.md` glob moves into
  `.markdownlint-cli2.jsonc` because the action passes none. Moving the lint forward means moving
  that SHA. (#916)

- The Deno pin check now uses NEAT-AI-core's canonical `scripts/check-deno-pin.sh`, copied here
  byte-for-byte and run by `quality.sh` and, in CI, by `.github/deno_pin_check_test.ts`, in place of
  this repository's own pin tests. The issue is in NEAT-AI-core (#1059).
- NEAT-AI 8.0.4 → 9.1.30. The XOR determinism test turns background training off (`trainPerGen: 0`),
  MNIST evolves without backpropagation because the Rust trainer cannot train with `CROSS_ENTROPY`,
  and the CRISPR example no longer needs its HYPOT workaround (#908).
- The cart-pole example now scores every candidate on 30 perturbed starts instead of 10, and its
  tests use the same setting. At 10, a champion could reach the solved target by overfitting (about
  280 steps on unseen starts); at 30 it balances for about 450–490 (#908).
- NEAT-AI 8.0.1 → 8.0.4. The native-scorer helper now fails loudly when a NEAT-AI-scorer clone does
  not build, results with a non-finite error or score throw instead of showing `0`, and the XOR
  README no longer promises exactly repeatable runs (#906).

- `tsp_two_opt` (both the single-instance path and the `pcb442` hybrid chunks) now drives
  `Creature.evolveRL()` through a `TwoOptAdapter` `EpisodeAdapter` subclass instead of NEAT-AI's
  legacy object-shaped episode API, which is being removed upstream. The episode error is still
  `1 - improvementRatio`, and Metropolis-Hastings episodes now draw from a PRNG seeded per episode,
  so rollouts reproduce. Every event-driven example now calls `evolveRL()`, and the docs no longer
  describe the legacy API (#905).

- Native scorer setup uses the canonical installer and an installed executable, allowing owned Cargo
  intermediates to be reclaimed while examples keep scoring
  [NEAT-AI (#4212)](https://github.com/stSoftwareAU/NEAT-AI/issues/4212).

- `fetchDataset` (`common/data_cache.ts`) gained an optional `onProgress(bytesWritten)` callback
  reporting the cumulative bytes written to the `<path>.part` scratch file. It replaces the fixed 50
  ms wall-clock wait in the atomic-write unit test with the real event, so the unit suite no longer
  races the clock (#852).
- The PR-summary archive is now a single corpus at `docs/archive/pr-summaries/pr-summary-<PR>.md`;
  the 195 summaries that sat loose in `docs/archive/` moved there and `CONTRIBUTING.md` records the
  convention (#792).
- MNIST training/selection cost switched from `CATEGORICAL_ERROR` (non-differentiable
  `1 − argmax accuracy`) to `CROSS_ENTROPY` (softmax + cross-entropy). Top-1 argmax accuracy is
  still reported but no longer drives evolution (#523).
- Fresh-run seeds for `mnist_classification`, `stock_market`, `adaptive_mutation`,
  `discovery_at_scale`, `memetic_evolution`, and `crossover` now use the data-derived
  `Creature.forDataset(...)` factory instead of the legacy bare constructors. Seed weights and
  biases stay random and all structural growth beyond the seed still comes from the unchanged
  mutation operators — see [`docs/factory_adoption.md`](docs/factory_adoption.md) (#517).
- `@stsoftware/neat-ai` pinned to `6.0.3`, picking up the upstream `FineTunePopulation` fix that
  rejected a legitimate score of exactly `0` and broke `./adaptive_mutation/run.sh` (#702).

### Fixed

- The tests of eleven examples no longer depend on one lucky seed. They take the first of ten runs
  that does well, so another processor or a newer NEAT-AI doesn't turn them red (#933).
- The MNIST `--timeout` integration test runs again in CI and `quality.sh`: its filter matched no
  test name. A filtered test run that runs no test now fails (#948).

- The CRISPR injection example uses exported neuron names when projecting live champions, so an
  output without a UUID no longer leaves `gene-hidden-0` with no outward connections (#946).

- CI builds the Backpropagation training library for the baseline x86-64 CPU instead of the build
  runner's own (`target-cpu=native`), so unit tests on a runner with an older CPU no longer crash
  with an illegal instruction (#913).

- CI now does the same for NEAT-AI's own `libneat_ai`, so the unit-test and example jobs no longer
  stop with an illegal instruction on a runner that lacks the build runner's CPU features (#946).

### Removed

- Deno: `deno.json`, `deno.lock`, `.deno-version`, `bump-deps.sh`, `bump_deps.ts`, the workflows
  `deno-audit.yml`, `deno-outdated.yml`, `deno-pin-sync.yml` and `deno-security-update.yml`, and the
  last 54 test files in TypeScript. Nothing formats the Markdown documents any more, and nothing
  measures coverage: it only measured those tests (#934).
- The TypeScript and the shell scripts in `common/` that no example uses any more, with their 215
  tests, and `.oss-scanner/warm_cache.ts`. What the examples share is the Rust library in the same
  folder (#933).
- `tsp_two_opt/tsp_two_opt.ts`, `agent.ts`, `environment.ts`, `gene_injection.ts`, `hybrid.ts`,
  `svg.ts` and their 61 tests. The Rust program's seven tests, and those of `common/cities.rs`,
  replace them. `common/tsp_instances.ts`, which no example used any more, is gone too, with its 21
  tests, and so is `legacyJSONFromCreature` in `common/legacy_types.ts`, with its two (#933).
- `tsp_constructive/tsp_constructive.ts`, `agent.ts`, `environment.ts`, `svg.ts` and their 49 tests.
  The Rust program's nine tests, and those of `common/cities.rs`, replace them.
  `common/milestone_chart.ts`, which no example used any more, is gone too, with its eight tests
  (#933).
- `lunar_lander/lunar_lander.ts`, `physics.ts`, `scenarios.ts`, `svg.ts`, the benchmark and their
  108 tests. The Rust program's twelve tests, and those of `common/film.rs` and
  `common/line_chart.rs`, replace them. `common/outcome_bar_chart.ts`, which no example used any
  more, is gone too, with its 13 tests (#933).
- `maze_navigation/maze_navigation.ts`, `maze.ts`, `agent.ts`, `svg.ts`, `evolve_once_cli.ts` and
  their 46 tests. The Rust program's eight tests, and those of `common/grid.rs` and
  `common/film.rs`, replace them (#933).
- `snake_game/snake_game.ts`, `snake.ts`, `agent.ts`, `svg.ts` and their 48 tests. The Rust
  program's ten tests and those of `common/film.rs` replace them. `common/episode_runner.ts`, which
  no example used any more, is gone too, with its nine tests (#933).
- `mountain_car/mountain_car.ts`, `physics.ts`, `svg.ts` and their 45 tests. The Rust program's nine
  tests and those of `common/film.rs` replace them (#933).
- `cart_pole/cart_pole.ts`, `physics.ts`, `svg.ts` and their 41 tests. The Rust program's nine tests
  and those of `common/film.rs` replace them (#933).
- `discovery_at_scale/discovery_at_scale.ts`, its `svg.ts`, its benchmark and its 27 tests. The Rust
  program's four tests replace them. Nothing else used `common/synthetic_data.ts`, so it is gone
  too, with its 8 tests (#933).
- `synthetic_synapse/synthetic_synapse_example.ts`, its `svg.ts`, its benchmark and its 20 tests.
  The Rust program's two tests, and the tests of NEAT-AI and NEAT-AI-core, replace them. Nothing
  else used `common/feed_forward_network.ts`, or `writeBinaryDataset` and `generateNetworkDataset`
  of `common/synthetic_data.ts`, so they are gone too (#933).
- `adaptive_mutation/adaptive_mutation.ts`, its `classification_task.ts` and `svg.ts`, and their 46
  tests. The Rust program's five tests replace them (#933).
- `neuron_pruning/neuron_pruning.ts`, its `svg.ts` and its 29 tests. The Rust program's three tests
  and NEAT-AI-core's own tests of pruning replace them (#933).
- `suggest_improvements/`. Its seven suggestions were fixed text, and all of them were carried out
  long ago. What it evolved was a made-up score for that text (#933).
- `crispr_injection/crispr_injection.ts`, its `svg.ts` and its 22 tests. `injectGene`, which the
  travelling salesman example also uses, is in `tsp_two_opt/gene_injection.ts` now, with its six
  tests. The Rust program has four tests of its own (#933).
- `xor_classification/xor_classification.ts`, its `svg.ts` and its 30 tests, its saved champion and
  milestones in `docs/data/` and their two charts. The Rust program's three tests, and those of the
  code that it shares with other examples, replace them (#933).
- `memetic_evolution/memetic_evolution.ts`, its `svg.ts` and its 27 tests. The Rust program's four
  tests, and those of the code that it shares with other examples, replace them (#933).
- `mcmc_acceptance/mcmc_acceptance.ts`, its `svg.ts` and its 16 tests. The Rust program's seven
  tests, and those of the code that it shares with other examples, replace them (#933).
- `crossover/crossover_example.ts` and its 36 tests. The Rust program's four tests, and those of the
  code that it shares with other examples, replace them (#933).
- `discovery/discover_missing_neuron.ts`, its 24 tests and its benchmarks. The Rust program's three
  tests, and those of the code that it shares with other examples, replace them (#933).
- `evolution_showcase/evolution_showcase.ts` and its 21 tests. The Rust program's five tests, and
  the two of `common/by_hand.rs`, replace them (#933).
- `intelligent_design/improve_squash_example.ts`, its 20 tests and its benchmarks. The Rust
  program's five tests, and the six of the code that it shares with other examples, replace them
  (#933).
- `ockham_pruning/ockham_pruning.ts`, `common/ensure_neat_ai_ockham.sh` and their eleven tests. The
  Rust program reads no journal and starts no other program; its two tests replace the rest (#933).
- `getting_started/hello_neat.ts` and its four tests. The Rust program and its two tests replace
  them (#931).
- The `CATEGORICAL_ERROR` scorer probe call, the `MNIST_REQUIRE_NATIVE_SCORER` switch, and the
  options NEAT-AI no longer reads: `addNeuronRate` and the evolve-level `trialSeed` (#906).

### Security

- **CodeQL scans PRs into milestone branches (NEAT-AI-Discovery#2651).** `codeql.yml` ran only on
  PRs into `Develop`, so a milestone's sub-issue PRs were first scanned at the rollup. Its filter
  now includes `milestone/*`. (#936)
- **A crashed Semgrep scan now fails its check (NEAT-AI#4425).** `semgrep ci` exits 0 by default
  when Semgrep itself fails, so the check could pass without a completed scan. `semgrep.yml` now
  passes `--no-suppress-errors`. (#929)

- **CI fixes from the family's security scan.** The Semgrep job no longer receives
  `SEMGREP_APP_TOKEN`: `semgrep ci` refuses `--config` when that token is set (#919).
  `deno-pin-sync.yml` pins NEAT-AI-core's reusable workflow to a commit SHA, because it receives
  this repository's push credentials, and the pin policy test now covers reusable workflows (#920).

- The CI `markdownlint-cli2` install now runs with `--ignore-scripts`, so a compromised package — or
  any of its unpinned transitive dependencies — cannot execute an npm lifecycle script on the
  pull-request runner. A repository-wide workflow policy test holds the rule for every future npm
  install (#849).

### Documented

- The root `README.md` now leads with this repository's NEAT-AI family social preview
  (`neat-ai-examples.png`), hot-linked from the hub so the artwork stays in one place and keeps
  working in light and dark modes (#803).
- The PR-summary archive is consolidated at `docs/archive/pr-summaries/pr-summary-<PR>.md`; the 195
  summaries stranded on the old flat `docs/archive/` path moved into it, and
  [`CONTRIBUTING.md`](CONTRIBUTING.md) now names that path as the convention (#792).
- Milestones — the return value of `evolveDir` and the `evolverl_milestone` events from `evolveRL` /
  `evolveEnv` — are the supported telemetry surface for the noise → competent story (#298).
- [`docs/event-driven-evolution.md`](docs/event-driven-evolution.md) now records the five
  reinforcement examples as migrated (they all call `Creature.evolveRL()`) instead of showing an
  unticked scoreboard, and names `evolveRL()` rather than `evolveEnv()` as the event-driven API
  (#787).
- [`docs/factory_adoption.md`](docs/factory_adoption.md) now records `evolution_showcase` as
  migrated (#534 shipped), charts Group A as complete, and names Group B/C as the open remainder
  instead of deferring them "once Group A is complete" (#788).
- [`docs/neat_ai_feature_audit.md`](docs/neat_ai_feature_audit.md) refreshed so it stops
  contradicting the README that declares it the source of truth: the binary `.bin` row names the
  twelve emitting examples, the MNIST and synthetic-synapse rows are marked resolved with their
  superseded wording struck through, and the register lists the two missing TSP READMEs (#790).
