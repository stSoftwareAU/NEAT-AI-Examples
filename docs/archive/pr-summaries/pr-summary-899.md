## Summary

`pruneConstantNeurons` no longer folds constants with its own TypeScript code. It now calls
NEAT-AI's released `foldTracedConstantsIndexed` adapter, which runs the fold on the shared Rust
compaction engine (NEAT-AI-core#779, NEAT-AI#4196). The fold covers constant bias folding, neuron
removal and synapse re-indexing. The audit merged in #900 found this function was the only
duplicated compaction rewrite in the repository, and that is still true. The demo keeps the parts
that are its own: constant injection, variance detection, analytical conversion, held-out scoring,
the fold report SVG and milestone telemetry. Closes #899.

## Spec

### Intent and Rationale

- The released adapter's indexed transport has the same shape as the demo's analytical `Network`:
  original indices in, surviving neurons, `[edge, from, to]` triples and fold records out. So the
  wrapper only converts the arrays and writes the result back into `network`.
- Used `foldTracedConstantsIndexed` rather than the UUID-based `foldTracedConstants`, because the
  demo prunes an index-based analytical copy and not a `Creature`. Converting back to a
  `CreatureExport` would add a round trip that nothing in the demo needs.

### Essential Design Decisions

- There is no TypeScript fallback and no `try/catch`. When core refuses (for example, a constant
  that is not a hidden neuron), the call throws, and `network` is only rewritten after core returns,
  so it stays unchanged. The old fold silently deleted an output or input neuron in that case.
- Input neurons carry a bias of `Infinity` after `networkFromCreature`, and core rejects non-finite
  parameters. The request therefore sends `0` for input biases (the forward pass never reads them),
  and the result puts the original input biases back.
- Records and synapse order come from core and are not re-sorted here. The existing parity test pins
  the order: records by original index, ascending targets, surviving edges in original order.
- No new compaction call was added anywhere else. The evolved champion that is saved remains the
  original `Creature`; only the analytical copy is pruned.

### Undiscoverable Facts

- Intent revalidation: clear — reviewed Develop@6129fe4843f9 — since 2026-11-26T07:33:24Z (issue
  opened) — 0 overlapping, 0 cited by an owner, 0 delivered by this issue. Classification:
  **actionable**.
- On 5 December 2026, `gh issue view` showed NEAT-AI#4196 CLOSED at 2026-12-05T08:03Z. It was
  delivered through NEAT-AI PRs #4205, #4210 and #4211. NEAT-AI 7.1.50, which this repo already
  pins, exports `foldTracedConstantsIndexed` from `mod.ts`. 7.1.52 ships the same file unchanged
  (checked by diffing the jsr sources). An earlier run found core#779 closed on 1 December.
- Core's refusal text for a non-hidden index is `invalid traced hidden neuron: <index>`. I took it
  from a real call to the adapter, not from documentation.
- The canonical activation codes (`IDENTITY=0`, `LOGISTIC=6`, `TANH=7`) come from the adapter's
  documented request type. NEAT-AI's `SquashType` enum is not exported from `mod.ts`, so the demo
  keeps a three-entry map.

## Evidence

Backend/CLI change. No UI file is touched. The committed screenshots are unchanged, because the
gate's regenerated SVGs were reverted.

```mermaid
flowchart LR
    E[Evolved Creature] --> J[Saved champion.json]
    E --> A[Analytical network]
    A --> I[Constant injection and variance detection]
    I --> P["pruneConstantNeurons<br/>(thin wrapper)"]
    P -->|indexed request| R["foldTracedConstantsIndexed<br/>shared Rust engine"]
    R -->|neurons, edge triples, records| P
    P --> S[Held-out scores and fold report]
```

- Parity: before the change, I called the adapter on the frozen chained-fold fixture from #900. It
  returned the same biases as the old TS fold (`0.375`, `1.5`, `-1.25`), the same four surviving
  edges and the same records. After the switch, the existing parity tests pass unchanged.
- Re-audit on the final head:
  `git grep -nE "\.compact\(|compactVariants|compactUnused|\.simplify\(|foldTracedConstants|foldConstants"`
  over `*.ts`/`*.sh` finds only the new call in `neuron_pruning/neuron_pruning.ts`.

### Audit record (from #900, re-checked)

| Source area                                                     | Finding                                                                                                                |
| --------------------------------------------------------------- | ---------------------------------------------------------------------------------------------------------------------- |
| `neuron_pruning/neuron_pruning.ts`                              | `pruneConstantNeurons` was the duplicated structural rewrite. It now delegates to the released Rust-backed adapter.    |
| `synthetic_synapse/synthetic_synapse_example.ts`                | `pruneCreature` removes recorded synthetic edges below a threshold. This is a strategy, not compaction, so it is kept. |
| `discovery/discover_missing_neuron.ts`                          | `createCrippledCreature` removes a named neuron to set up the demo. It is not compaction.                              |
| `crispr_injection/crispr_injection.ts`, `tsp_two_opt/hybrid.ts` | `injectGene` adds a gene and remaps indices. It does not compact.                                                      |
| `intelligent_design/improve_squash_example.ts`                  | Squash scan and application only, with no structural compaction.                                                       |
| Factory seed paths (MNIST, stock market, …)                     | These delegate to `Creature.forDataset`, and pruning is owned upstream.                                                |
| Other examples, shared helpers and scripts                      | No compaction API call and no equivalent local rewrite.                                                                |

## Test Plan

- Added
  `neuron_pruning/neuron_pruning_test.ts::pruneConstantNeurons - refuses a non-hidden constant and leaves the network unchanged`:
  - Folding output neuron 5 or input neuron 0 throws `invalid traced hidden neuron: <index>`, and
    the network value stays unchanged.
  - Allowed control: on the same network, folding hidden neuron 2 succeeds with targets
    `[3, 4, 5, 6]`. That leaves 6 neurons and the input biases keep their pre-prune value.
  - Red before the fix: on the old TS fold the test failed with
    `AssertionError: Expected function to
    throw.` The input-bias assertion failed (`0` against
    `Infinity`) on the intermediate head, before the input-bias restoration.
- Unchanged existing tests guard parity. They pass on the head:
  - `pruneConstantNeurons - freezes chained folds, removal reports and held-out scores` checks a
    chained fold, 7 → 5 neurons, 11 → 4 synapses, exact records and held-out score `-0.078125`.
  - `pruneConstantNeurons - preserves genuine Creature serialisation without pruning the champion`.
  - `pruneConstantNeurons - bias-fold preserves forward outputs to floating-point` covers random
    LOGISTIC/TANH networks.
  - `pruneConstantNeurons - records bias-fold targets per pruned neuron`.
  - `pruneConstantNeurons - returns empty when no constants are supplied`.
  - The `runNeuronPruningDemo` tests.
- No existing test was edited or removed.
- `deno test --frozen --allow-read --allow-write --allow-env --allow-net --allow-ffi neuron_pruning/neuron_pruning_test.ts`:
  26 passed, 0 failed.
- `timeout 1500 ./quality.sh < /dev/null` exited 1:
  - Passed: format, bash syntax, lint and type check.
  - Unit tests: 1483 passed, 0 failed. The MNIST integration and driver suites passed.
  - Every example run passed, including **Neuron Pruning Demo**.
  - The only failure was the MNIST example. It could not download `train-labels-idx1-ubyte.gz`
    (`fetch failed`). Running `curl` against that URL from this container returns
    `CONNECT tunnel failed, response 403`, which is the sandbox proxy, so the failure has nothing to
    do with this change.
  - The `neat_ai_backpropagation library/binary was not found` lines are evolveDir worker logging
    and do not fail any test.

## Deno regression avoided

Used Deno's own fmt, lint, check and test, and the existing jsr pin. `deno.lock` is unchanged.

## Not done / not checked

- I did not bump the NEAT-AI pin in this diff. 7.1.50 already has the adapter. The worker's normal
  `bump-deps.sh` sync picks up 7.1.52, which ships the same adapter file unchanged.
- No benchmark was run. The neuron-pruning demo has no `*_bench.ts`, and its fold runs once per run
  on a small analytical network.
- I did not run the MNIST example end to end, because the dataset host is blocked here.
