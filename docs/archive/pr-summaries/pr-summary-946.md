## Summary

Use the creature export's canonical neuron names when projecting a live champion for CRISPR
injection. Constructor-built outputs without a UUID now receive the gene's outward connections.
CRISPR and the TSP hybrid share the projection helper, replacing both local `auto-N` projections.

Also repair CI: `libneat_ai` is now built for the baseline x86-64 CPU, not the build runner's own,
so the jobs that download it no longer stop with `Illegal instruction`.

Closes #946

## Spec

### Intent and Rationale

- The old projection named an unnamed output `auto-N`, while `createGene` targets `output-0`.
  `injectGene` omitted those unmatched edges, leaving the gene's hidden neurons without an exit.
  Reading names from the real export fixes the mismatch without changing the gene or its splicer.

### Essential Design Decisions

- `common/legacy_types.ts::legacyJSONFromCreature` owns the projection. Its callers are
  `spliceGeneIntoChampion` in CRISPR and `spliceCrisprGene` in the TSP hybrid. Indices, weights,
  biases, squashes and synapse types retain their existing projection behaviour.
- The phase-one seed remains `new Creature(INPUT_COUNT, OUTPUT_COUNT)`. Injection constructs and
  validates a separate creature; it does not replace the champion's state in place.
- The `neat-ai-library` job in `.github/workflows/quality.yml` exports `RUSTFLAGS="-D warnings"`.
  That replaces the `target-cpu=native` in NEAT-AI's `.cargo/config.toml`, as the `training-library`
  job already does for Backpropagation (#913). The library is built on one runner and run on others.

### Undiscoverable Facts

- Intent revalidation: review — reviewed Develop@5269dfb3dbad — since 2026-12-29T23:59:06Z (issue
  opened) — 1 overlapping, 0 cited by an owner, 0 delivered by this issue — INCOMPLETE:
  `Creature.validate` is named without a directory and is not a file at the root of Develop, so it
  was not checked; `injectedCreature.validate` is named without a directory and is not a file at the
  root of Develop, so it was not checked; `quality.yml` is named without a directory and is not a
  file at the root of Develop, so it was not checked. Classification: **actionable**.
- Reviewed commit `5269dfb3dbadf74f41a738f4192175106a149fdf` and PR #947 through GitHub. Its
  native-library setup does not change the CRISPR projection. API checks of the actual
  `.github/workflows/quality.yml` and CRISPR paths found no superseding fix. The validation names
  are symbols, not root files; the pinned library's serialisation and validation code were read.
  `INTENT.md` is absent on Develop (API returned 404).
- The CI failure: `Examples` and `Unit tests + coverage` on `7f121ad` both exited 132
  (`Illegal instruction`) once native code was in use. NEAT-AI `v9.1.178`'s `.cargo/config.toml`
  sets `target-cpu=native` and says never to copy the library between machines. GitHub runners
  differ in CPU, which is why the same job could pass on an earlier pull request.
- Local checks used `libneat_ai` built from the pinned `v9.1.178` tag, and
  `libneat_ai_backpropagation` from its `Develop`, both with the workflow's build commands.

## Evidence

This is a library-conversion, CLI and CI fix with no visual surface change.

```mermaid
flowchart LR
    champion[Live champion] --> projection[Shared projection<br/>canonical export names]
    projection --> injection[injectGene]
    injection --> result[Fresh validated creature]
```

- Deterministic reproduction used Develop's unchanged CRISPR module in a temporary sibling file,
  exposing its existing projection → injection → import → validation sequence to the regression
  tests. Both constructor-built cases failed at validation with
  `ValidationError: hidden neuron gene-hidden-0 has no outward connections`; the exported/imported
  control passed. This was a validation failure, not an import failure. The fixed path passes all
  three cases. Temporary reproduction files were removed.
- `crispr_injection/crispr_injection_test.ts` covers constructor-built champions with no hidden
  neurons, a hidden layer, and an exported/imported control. Each checks gene edges, preserved host
  neurons and connections, unchanged champion export, validation and finite activation.
- The illegal instruction cannot be reproduced on one machine, because the library is built and run
  on the same CPU. The evidence is the CI exit code and the upstream build config above. With the
  `RUSTFLAGS` fix removed, the new workflow test fails for `neat-ai-library`; with it, it passes.
- Provenance: #946 — crispr_injection fails at random: hidden neuron gene-hidden-0 has no outward
  connections.

## Test Plan

- Added two tests in `common/legacy_types_test.ts`: canonical input/output names with preserved
  hidden names, and a round trip preserving exported neurons and synapses.
- Added three `spliceGeneIntoChampion` regressions in `crispr_injection/crispr_injection_test.ts`.
  Existing tests and assertions remain, including idempotence, host non-mutation, typed IF synapses
  and the real two-phase evolution flow.
- The affected TSP caller retains coverage in `tsp_two_opt/hybrid_test.ts`, including
  `spliceCrisprGene — adds the two gene hidden neurons to the host` and
  `runHybridEvolution — CRISPR splicing fires on a stalled chunk and grows the host`.
- Added one test in `.github/quality_workflow_test.ts`: it runs each shared library job's build
  script with a stub `cargo` and checks the `RUSTFLAGS` it receives. All 18 tests in the file pass.
- The focused suite passed **72 tests**: `common/legacy_types_test.ts`,
  `crispr_injection/crispr_injection_test.ts`, `tsp_two_opt/hybrid_test.ts`,
  `tsp_two_opt/agent_test.ts`, `tsp_two_opt/environment_test.ts` and
  `tsp_two_opt/tsp_two_opt_test.ts`.
- The three `Examples` job steps passed locally: `./intelligent_design/run.sh`,
  `DISCOVERY_QUICK=1 ./discovery/run.sh` and `SUGGEST_QUICK=1 ./suggest_improvements/run.sh`.
- `actionlint` passed on `quality.yml`.
- `timeout 1750 ./quality.sh < /dev/null` **exited 1**. Formatting, Bash syntax, Deno pin, lint,
  type checking, **1,543 parallel tests (75 steps)** and both isolated MNIST test groups passed, as
  did every example except the two below, including CRISPR and both TSP runs.
- The two gate failures are limits of the local container: the Ockham Pruning example needs the
  `neat_ai_ockham` tool, which is not installed, and the MNIST example could not download its
  dataset (`fetchDataset: failed to download`). The gate's generated SVG changes were restored.

## Merge verification

- GitHub CI must pass on the pushed head. The two examples that failed locally have not passed in a
  local run of the full gate.

## Not checked and remaining risk

GitHub CI for the repaired head and macOS execution were not run. A baseline build is slower than a
host-tuned one; only CI's copy of the library changes, not local `runlib.sh` installs.
