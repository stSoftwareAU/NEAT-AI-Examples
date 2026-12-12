## Summary

Before: the examples assumed readers already knew NEAT-AI. There was no first program to start from,
nothing showed the Rust tools in the NEAT-AI family, and several runners kept going quietly when a
required piece was missing. NEAT-AI 8 trains networks only in Rust, so without
NEAT-AI-Backpropagation every `evolveDir` run still evolved but skipped all its training, and the
example showed less than its README promised.

After: a beginner can follow **Start here** in the main README, run `./getting_started/run.sh`, and
read a step-by-step explanation of every line. A new **Ockham Pruning** example shows a family tool
at work on an evolved champion. Runners stop with clear instructions when a required Rust library or
program is missing, instead of carrying on with less.

## What changed

### Added

- `getting_started/`: the smallest complete program. Create a random network, evolve it on XOR with
  `evolveDataSet`, ask it for answers, save and reload it. The README explains each step and the
  vocabulary (neuron, synapse, weight, generation) and shows real output.
- `ockham_pruning/`: evolve a 4-bit parity network from `new Creature(4, 1)`, then run
  `neat_ai_ockham` on the champion. One run went from 30 to 24 synapses with all 16 cases still
  right and the score up from 0.9778 to 0.9844.
- `common/ensure_neat_ai_backpropagation.sh` and `common/ensure_neat_ai_ockham.sh`: find or build
  each Rust piece from a sibling clone and fail loudly with instructions, with tests for each.
- Main README: a **Start here** section (what to install, which clones are required and which are
  optional, a suggested order), and a map of the whole NEAT-AI family with a dependency diagram.

### Changed

- NEAT-AI 8.0.1 → 8.0.4.
- `ensure_neat_ai_native_scorer.sh`: a missing NEAT-AI-scorer clone still means the built-in
  WebAssembly scorer, but a clone that fails to build is now an error rather than a silent fallback.
- Results with a non-finite error or score now throw (`finalErrorAndScore`) instead of being shown
  as `0`.
- CI Examples job checks out NEAT-AI-Backpropagation and installs Rust so the examples can train.
- `xor_classification/README.md` no longer promises that two runs with the same seed give the same
  champion (see below).

### Removed

- The `ensure_rust_scorer_supports_cost CATEGORICAL_ERROR || true` call and the
  `MNIST_REQUIRE_NATIVE_SCORER` switch.
- Options NEAT-AI no longer reads: `addNeuronRate` (cart_pole, mountain_car, lunar_lander,
  snake_game, maze_navigation) and the evolve-level `trialSeed` (cart_pole, mountain_car).

No warm starts are added: both new examples start from `new Creature(inputs, outputs)`; Ockham works
on the champion that run evolved from random noise.

## Test Plan

- `./quality.sh` on this branch: format, bash syntax, lint, type check and every example pass,
  including the two new ones.
- Unit tests: 1506 pass. Two failures, both traced to NEAT-AI rather than this branch:
  - `evolveXorController is deterministic for a fixed seed` fails in most runs once the Rust
    training library is installed. It fails the same way on `Develop` without these changes.
  - `.github/detect_code_changes_test.ts` failed once with a broken pipe under parallel load and
    passes on its own.
- `adaptive_mutation` failed once out of three runs: NEAT-AI's squash tracker can pick the retired
  `HYPOT` squash (`uniqueSquashCandidates` in `src/mutate/ModSquash.ts` uses `Activations.list()`,
  which includes retired squashes), and `rust_scorer` refuses it.
- CI repair (`Unit tests + coverage`):
  - `crispr_injection` now sets `squashEffectiveness: { enabled: false }` so the biased squash draw
    cannot pick the retired `HYPOT` squash that `rust_scorer` rejects
    (`ScorerStrictError: Unknown
    squash function: HYPOT`). This PR is what switches the Rust
    scorer on in the unit tests (the old `CATEGORICAL_ERROR` probe that turned it off is removed),
    which exposed the NEAT-AI defect. The fix for the cause is on NEAT-AI branch
    `fix-biased-squash-retired`; drop the workaround once it is released and adopted. The failure is
    seed-dependent, so no deterministic test of the example covers it; the upstream branch carries
    one.
  - `maze_navigation_test.ts` "champion reaches the goal under the default seed" runs with
    `timeoutMinutes: 20`. The same seed took 33 s to 136 s locally, and on the CI runner the default
    5-minute backstop expired at score -0.147 after 1237 generations. The assertions are unchanged.

## Not verified

- The new Backpropagation build step in the CI Examples job (runs for the first time on this PR).
- GPU Discovery (no GPU here; the examples that need it were run on CPU as before).

## Upstream problems found (NEAT-AI)

- Evolution continues with only log messages when the Rust training library is missing.
- Runs with the same seed are not repeatable (above), even with `sparseRatio` and
  `globalBreedingRate` fixed.
- The squash tracker can choose retired squashes (above).
- Discovery and worker logs ignore `logLevel`, and Discovery is still attempted on CPU-only
  machines.
