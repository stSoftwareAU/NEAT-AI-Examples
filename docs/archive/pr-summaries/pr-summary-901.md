## Summary

### Rust traced-constant cutover — 5 December 2026

The staged change replaces `pruneConstantNeurons`'s bias arithmetic and graph deletion with the
public `foldTracedConstantsIndexed` adapter. TypeScript only packs the analytical network into
numerical buffers, maps original indices for the SVG report, and publishes the result after the
entire response is converted. Constants remain caller-selected observations; no new detection,
cleanup or compaction calls are introduced. The random evolution seed and champion are unchanged.

The canonical core pass preserves simultaneous traced values, original synapse accumulation order,
f64 bias arithmetic, sorted original-index reporting and unselected neurons. The safe whole-creature
pipeline is not a substitute: it detects structural constants itself and performs additional
rewrites.

This cutover is **not release-ready** until the additive `tracedConstants` core mode and public
TypeScript adapter are merged and released. The committed dependency remains 7.1.41; no production
dependency points to an unmerged revision. Normal `./bump-deps.sh` must install the compatible
release and refresh the lockfile before this staged source change can merge.

Verification against the local `local-compaction-indexed` WASM64 build (not a release):

- The five frozen `pruneConstantNeurons` tests pass unchanged, including chained observed values,
  exact reports, held-out scores and the unchanged saved champion.
- An exact whole-network and report comparison with the legacy implementation passes at 268 neurons
  / 9,665 edges / 32 removals and 780 neurons / 79,651 edges / 96 removals.
- Initial transport benchmarks under concurrent CI load measured legacy/indexed times of 23.4/17.1
  ms and 95.5/94.8 ms respectively. These are diagnostic timings, not a release performance claim;
  quiet final timings remain required. The prior JSON transport was 27.4 times slower on the larger
  fixture and is not used by this cutover.
- Input neurons carry an unused Infinity bias sentinel in the analytical view. Buffer packing sends
  zero for this unused slot, and decoding preserves the original input metadata. All computational
  parameters still pass Rust's finite-value checks.
- The 18 analytical tests pass with type checking; seven evolution/rendering tests are outside this
  focused run. Formatting and lint pass. Native core tests cover the frozen fixture, explicit f64
  observations, duplicate nomination handling, indexed packet remapping and atomic refusal of
  invalid graphs.
- Full Examples quality and released-artifact verification remain release gates. No original
  expectation has been changed or skipped in the frozen parity suite.

Local reproduction uses a temporary Deno config combining this repository's imports with the
prepared NEAT-AI checkout's imports and mapping `@stsoftware/neat-ai` to that checkout's `mod.ts`.
The checkout must have the locally built WASM64 bundle and matching generated digest expectations;
the `fold_traced_constants_indexed` export must be present. Run:

```sh
deno test --config /path/to/local-config.json --allow-all \
  --filter pruneConstantNeurons neuron_pruning/neuron_pruning_test.ts
```

This overlay and the local bundle are diagnostic only and are not committed as dependency pins.
After the compatible release is available, run `./bump-deps.sh`, verify the released artefacts, then
run the normal quality workflow and performance comparison before merging this draft.
