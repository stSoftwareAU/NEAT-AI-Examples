## Summary

PR #903 completed the Examples compaction migration and pinned released NEAT-AI 7.1.53. This
follow-up keeps its Rust-backed `foldTracedConstantsIndexed` call and fixes the thin transport
boundary. No TypeScript graph rewrite, fallback or extra compaction rule is introduced.

Typed arrays silently truncate fractional and overflowing indices, and convert an unknown squash
code to zero. Consequently malformed caller data could reach Rust as a different valid request. The
wrapper now rejects lossy unsigned-32-bit indices and unknown analytical squash names before
packing. Rust continues to own graph validation, bias folding, removal and survivor selection.

Direct buffer-filling loops and preallocated survivor hydration avoid the overhead of repeated
`TypedArray.from` callbacks. The input bias sentinel is preserved, and the network is published only
after the returned survivor view has been converted. Demo selection, scoring, reports and the random
initial evolution seed are unchanged.

## Automated evidence

Three new behavioural regressions failed against #903 with `Expected function to throw`: lossy
constant indices, lossy synapse endpoints and an unknown squash. All three assert an unchanged
network on refusal. After the transport fix, all nine pruning tests pass against the actual
published NEAT-AI 7.1.53 package; no temporary import map or locally built WASM is used. The
standard `bump-deps.sh` workflow then updated the production pin to latest published 7.1.55. Both
releases contain byte-identical indexed adapters and pin the same core revision `ca0a73d` and
archive digest. The final full gate uses 7.1.55.

The existing genuine-Creature fixtures still check exact chained folds, reports, analytical outputs
and unchanged champion exports. No existing expectation was weakened or removed.

A quiet same-process comparison used the legacy implementation from Git history as an independent
oracle. It checked exact complete network and report equality, then warmed both paths for 30 pairs
and measured 100 pairs per size, alternating order. The large case ran first.

| Network                                  | Legacy mean | Rust adapter mean | Improvement |
| ---------------------------------------- | ----------: | ----------------: | ----------: |
| 780 neurons / 79,651 edges / 96 removals |   18.067 ms |         14.106 ms |       1.28× |
| 268 neurons / 9,665 edges / 32 removals  |    1.305 ms |          1.097 ms |       1.19× |

The earlier callback-packing run regressed: 17.025/34.638 ms for the large case and 1.376/3.706 ms
for the small case (legacy/Rust adapter). Those failed measurements and a separately labelled
contended run remain in the validation logs. These are warmed, host-specific comparisons, not a
universal latency guarantee. The legacy implementation is not retained in production or test source.

Full `./quality.sh` validation is run on the released dependency with the canonical scorer installer
using merged scorer source. The final result is recorded in the PR once the gate completes.
