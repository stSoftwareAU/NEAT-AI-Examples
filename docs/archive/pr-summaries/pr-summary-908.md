## Summary

Before: the examples used NEAT-AI 8.0.4. The XOR repeat test failed in most runs, the CRISPR example
turned off NEAT-AI's biased squash draw to avoid the retired HYPOT activation, and every MNIST
training task failed because the Rust trainer cannot train with `CROSS_ENTROPY`, while the run
carried on without saying so.

After: the examples use NEAT-AI 9.1.30, the newest release. The XOR repeat test passes, the CRISPR
workaround is gone, and MNIST turns background training off and its README explains why.

## What changed

### Changed

- `deno.json`: `@stsoftware/neat-ai` 8.0.4 → 9.1.30.
- `xor_classification/`: an optional `trainPerGen` option. The determinism test sets it to `0`,
  because NEAT-AI 9 makes seeded runs repeatable only without background training (NEAT-AI #4261).
  The README explains what the seed does and does not control.
- `mnist_classification/`: `trainPerGen: 0`. The Rust trainer takes only `MSE`, `MAE` and `RMSE`, so
  it refused every `CROSS_ENTROPY` training task. The README now says the example improves by
  evolution alone.
- README, `common/ensure_neat_ai_backpropagation.sh`, `common/ensure_neat_ai_native_scorer.sh` and
  `quality.yml`: no longer tie Rust-only training to NEAT-AI 8, and say NEAT-AI itself now refuses
  to start an `evolveDir` run without the training library (NEAT-AI #4262).

- `cart_pole/cart_pole.ts`, its README and `cart_pole/cart_pole_test.ts`: the example scores each
  candidate on 30 perturbed starts instead of 10, and the tests inherit that default so they guard
  the settings the example ships with. The generalisation test failed in CI (316.5 against a floor
  of 336) because a champion scored on 10 starts can reach the solved target while overfitting them.
  Over four seeds at 10 starts the held-out score ranged 280–406; at 30 starts it was 453–493 on the
  same held-out set. The assertion and its 0.7 floor are unchanged.
- `quality.yml`: a new `training-library` job builds NEAT-AI-Backpropagation and hands the library
  to the unit-tests job as an artefact. NEAT-AI 9 refuses to start an `evolveDir` run that trains
  when the library is missing, and on 8.0.4 those tests had quietly run without training. Building
  it inside the unit-tests job is reported by CodeQL as cache poisoning, so it has its own job.

### Removed

- `crispr_injection/`: the `squashEffectiveness: { enabled: false }` workaround. NEAT-AI 9 removed
  HYPOT and HYPOTv2, and the Rust core accepts SOFTMAX.

## Testing

- `./quality.sh` on 9.1.27 (the bot then bumped to 9.1.30) with the newest NEAT-AI-scorer,
  NEAT-AI-Backpropagation, NEAT-AI-Ockham and NEAT-AI-Discovery: 1,509 tests and all 31 example runs
  pass.
- The XOR determinism test passed 5 runs out of 5.
- `deno fmt --check` and `deno lint` are clean.

## Known issue

In about 1 of 18 local runs, the Getting Started XOR run stayed on a one-synapse network at error
0.25 for all 1,000 generations. The example reports this honestly and suggests a longer run. Nine
runs on 8.0.4 did not get stuck, which is too few to call it a regression.

## Governing issue and test changes

Closes #909.

Two existing tests changed, both because NEAT-AI 9 changed behaviour that #909 records with the
upstream requirement quoted verbatim:

- `xor_classification/xor_classification_test.ts::evolveXorController is deterministic for a fixed seed`
  sets `trainPerGen: 0`. Obsolete: seeded repeatability with background training on. Remaining: the
  same seed and options give the same champion (neuron types, squashes, biases, synapse weights and
  `bestError`), covered by the same test.
- `.github/quality_workflow_test.ts::quality workflow — three parallel work jobs with no inter-job needs`
  adds `training-library` and lets unit-tests depend on it. Obsolete: unit-tests may depend only on
  `changes`. Remaining: the work jobs still have no needs on each other, and `training-library` must
  have no needs. Covered by the same test.
