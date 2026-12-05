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

This cutover is **not release-ready** until the public TypeScript adapter is merged and released.
The additive core mode is now published in core `v0.30.2`. The committed dependency remains 7.1.41;
no production dependency points to an unmerged revision. Normal `./bump-deps.sh` must install the
compatible release and refresh the lockfile before this staged source change can merge.

Follow-up verification after core PR #910 merged used its actual published WASM bundle at
`ca0a73d326567799f5bf024bb17f68c9d7339ce4`, through the candidate TypeScript adapter at `dd781c2`.
All 18 analytical tests passed with type checking, including all five unchanged frozen pruning
tests. Seven evolution/rendering tests were filtered from this focused run; this is not a full
Examples quality result or a published TypeScript dependency. The temporary import map remains
outside the repository. Full quality and the dependency update still wait for the TypeScript cutover
release.

Verification against local WASM64 builds (latest `local-compaction-preflight`, not a release):

- The five frozen `pruneConstantNeurons` tests pass unchanged, including chained observed values,
  exact reports, held-out scores and the unchanged saved champion.
- An exact whole-network and report comparison with the legacy implementation passes at 268 neurons
  / 9,665 edges / 32 removals and 780 neurons / 79,651 edges / 96 removals.
- Initial short timing runs were sensitive to JIT warm-up and garbage collection. A quiet control
  exposed 1.55x/1.25x regressions in the original indexed decoder. The adapter now validates a typed
  view of Rust's survivor triples, and this caller hydrates final edges directly, eliminating one
  intermediate object per edge. A shorter 15-warm-up/35-pair run had a worse large-case mean despite
  faster median/p90, including two approximately 150 ms pauses; that result is retained, not hidden.
- Final verification alternated legacy/indexed order every pair, warmed both for 30 pairs, then
  measured 100 pairs per size with the large size first. Exact graph/report comparisons still pass.
  Small-case mean legacy/indexed was 1.072/0.864 ms (median 0.984/0.744 ms); large-case mean was
  14.615/11.227 ms (median 10.192/9.004 ms; p90 19.473/15.671 ms). This is 1.24x/1.30x faster in the
  sustained workload. First timed samples after parity were 57.26/19.73 ms for the large case and
  1.57/0.91 ms for the small case; these are not cold-process latency measurements.
- Hydration separately exposed a full-JSON duplicate-prepass regression. Core's shared indexed
  duplicate predicate now avoids JSON when no merge is needed. Separate-process checks with five
  warm-ups and ten measurements averaged baseline/indexed 89.83/50.19 ms; reversing process order
  gave 72.49/52.33 ms. These hydration timings exclude JSON parsing and WASM initialisation.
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
