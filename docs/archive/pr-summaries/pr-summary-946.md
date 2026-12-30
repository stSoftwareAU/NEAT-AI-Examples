## Summary

Use the creature export's canonical neuron names when projecting a live champion for CRISPR
injection. Constructor-built outputs without a UUID now receive the gene's outward connections.
CRISPR and the TSP hybrid share the projection helper, replacing both local `auto-N` projections.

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
- Evolution checks used `libneat_ai` built from the pinned `v9.1.154` tag. The existing sibling
  checkout was older and could not serve the runtime's `options.seed` call. `NEAT_AI_LIB_PATH`
  pointed at the matching installed library for the focused tests, quick example and full gate.

## Evidence

This is a library-conversion and CLI fix with no visual surface change.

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
- Focused Deno formatting, linting and type checks passed. The focused suite passed **72 tests**:
  `common/legacy_types_test.ts`, `crispr_injection/crispr_injection_test.ts`,
  `tsp_two_opt/hybrid_test.ts`, `tsp_two_opt/agent_test.ts`, `tsp_two_opt/environment_test.ts` and
  `tsp_two_opt/tsp_two_opt_test.ts`.
- `CRISPR_QUICK=1 ./crispr_injection/run.sh` passed, including both evolution phases, injection
  validation and artefact generation.
- `timeout 1800 ./quality.sh < /dev/null` ran once and **exited 1**. Formatting, Bash syntax, Deno
  pin, lint, type checking, **1,542 parallel tests (75 steps)** and both isolated MNIST test groups
  passed. **23 of 24 examples passed**, including CRISPR and both TSP runs.
- The sole gate failure was the MNIST dataset download:
  `fetchDataset: failed to download .synthetic-mnist/data/train-labels-idx1-ubyte.gz`. A separate
  request to the same dataset host confirmed `curl: (56) CONNECT tunnel failed, response 403`. The
  gate's generated SVG changes were restored.

## Merge verification

- GitHub CI is pending. The full quality gate still needs a successful run where the MNIST dataset
  host is reachable; the observed download failure was not reported as a pass.

## Not checked and remaining risk

GitHub CI and macOS execution were not run. The local full gate remains red solely because the
container proxy blocks the MNIST download. No push or issue/PR lifecycle change was performed.
