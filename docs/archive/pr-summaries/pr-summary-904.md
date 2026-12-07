## Summary

The full Examples gate exposed nondeterministic fixed-seed XOR champions with NEAT-AI 7.1.55. This
dependency update consumes published 7.1.56, including the worker RNG fix from NEAT-AI #4224. The
standard `bump-deps.sh` workflow updates the package pin and lock; all other dependencies remain
unchanged.

The existing reproducibility assertion is preserved. The compact adapter continues to call the
released Rust/WASM API, with no additional runtime logic or fallback.

## Validation

The previous full gate passed all 22 example programs, both isolated MNIST suites and all static
checks. Its unit lane passed 1485 tests and failed only the existing fixed-seed XOR assertion. That
unchanged assertion passes against the upstream worker RNG fix.

The actual published 7.1.56 worker handler and processor match the tested upstream implementation
apart from registry import rewriting. The complete canonical `./quality.sh` run on the published
package is in progress; its final result is recorded in the PR before merge.
