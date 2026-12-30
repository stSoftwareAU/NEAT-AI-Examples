## Summary

Retain host constant neurons during gene injection, preserving their biases, outgoing weights and
downstream connectivity. Add regressions for the JSON splicer and both live-champion callers.

Closes #950

## Spec

### Intent and Rationale

- `injectGene` rebuilt the host from inputs, hidden neurons and outputs, dropping constants and
  their connections. Retaining the host's non-input, non-output neurons fixes that loss in the
  shared splicer.

### Essential Design Decisions

- Preserve host hidden/constant relative order before inserting gene neurons. Keep the existing
  reindexing, synapse translation and deduplication, and PR #949's canonical-name projection.
- The pinned library requires constants before hidden neurons in live creatures. Tests validate the
  live host first, then exercise both its canonical projection and interleaved legacy JSON.
- Empty-gene splicing preserves outputs. Real genes may intentionally change outputs; their tests
  check preserved host structure, gene connections, validation and finite activation.

### Undiscoverable Facts

- Intent revalidation: review — reviewed Develop@f70310afdfc2 — since 2026-12-30T11:49:38Z (issue
  opened) — 1 overlapping, 0 cited by an owner, 0 delivered by this issue — INCOMPLETE:
  `src/compact/CompactUnused.ts` is not a file at that path on Develop and no commit since the issue
  was opened touched it, so it was not checked; `src/compact/OrphanedNeuronCleanup.ts` is not a file
  at that path on Develop and no commit since the issue was opened touched it, so it was not checked
  Classification: **actionable**.
- Read commit `d4c1677a0df7a833aacb724b4f13fa17245b4471` and PR #949 through GitHub. The current
  default branch was still `f70310afdfc27c6dd895209332b3b237307822b2`; its filter still excluded
  constants. API checks confirmed `INTENT.md` and the two compaction paths are absent here, with no
  later commits for those paths. Both compaction files were inspected in the pinned
  [NEAT-AI v9.1.182 dependency](https://github.com/stSoftwareAU/NEAT-AI/tree/v9.1.182/src/compact).
- The container's installed native library was 9.1.179 and lacked `species.add`. Broader checks used
  `libneat_ai` built from the pinned v9.1.182 tag, the installed training library, and the installed
  native scorer for the quality gate.

## Evidence

- #950: injectGene silently drops a host's constant neurons and their synapses.
- Library/CLI behaviour is checked through real creature reconstruction, validation and activation
  in [CRISPR tests](../../../crispr_injection/crispr_injection_test.ts) and
  [TSP hybrid tests](../../../tsp_two_opt/hybrid_test.ts).

## Test Plan

- Added `injectGene preserves constants, host order and connections through reindexing` and
  `spliceGeneIntoChampion preserves a champion's constants and their contributions` in
  `crispr_injection/crispr_injection_test.ts`. They cover two distinct constant biases and outgoing
  weights, interleaved JSON order, host non-mutation, empty-gene output equality and real-gene
  wiring.
- Added `spliceCrisprGene — preserves host constants and their outgoing connections` in
  `tsp_two_opt/hybrid_test.ts`, covering the controller's real arity and live splice path.
- Before the production fix, all three new tests failed against the unchanged default-branch code
  with `ValidationError: hidden neuron host-hidden-1 has no inward connections` (CRISPR) or
  `ValidationError: hidden neuron host-hidden has no inward connections` (TSP). They pass after the
  fix. Existing tests and assertions were retained.
- Deno formatting, linting and type checking passed for the changed files and the TSP caller.
- The focused suite passed **75 tests**: `common/legacy_types_test.ts`,
  `crispr_injection/crispr_injection_test.ts`, `tsp_two_opt/hybrid_test.ts`,
  `tsp_two_opt/agent_test.ts`, `tsp_two_opt/environment_test.ts` and
  `tsp_two_opt/tsp_two_opt_test.ts`. It used
  `deno test --frozen --allow-read --allow-write
  --allow-env --allow-net --allow-ffi --allow-run=df,bash,git,deno`
  with stdin from `/dev/null`.
- `timeout 900 ./quality.sh < /dev/null` **exited 124** during Adaptive Mutation. Formatting, Bash
  syntax, Deno pin, lint, type checking, **1,559 parallel tests (75 steps)** and both isolated MNIST
  test groups passed. The CRISPR example and both TSP Two-Opt examples passed.
- The MNIST example failed downloading `t10k-images-idx3-ubyte.gz` from Google Storage. A direct
  Deno fetch confirmed the cause: `client error (Connect): unsuccessful tunnel`. Generated chart
  changes were restored.

## Merge verification

CI and completion of the full quality gate remain unverified.

## Not checked and remaining risk

macOS and GPU execution were not checked; local evolution used the CPU path. The gate timed out
before completing the remaining examples. No manual push was assigned or performed.
