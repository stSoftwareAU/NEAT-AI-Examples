## Summary

The MNIST `--timeout` integration test runs again in CI and in `quality.sh`. Its filter,
`--timeout override`, matched no test name, and `deno test` exits 0 when a filter matches nothing.
The filter is now `reports argv --timeout`.

Both gates now run each filtered MNIST test through `quality/run_filtered_test.sh`, which fails when
the filter runs no test. A renamed test can no longer drop out unnoticed.

Closes #948

## Spec

### Intent and Rationale

- `deno test` has no option that fails an empty filter, so a small wrapper adds that check. Both
  gates call the same script rather than each carrying its own copy.
- The wrapper counts tests from deno's JUnit report, not the console summary. Test output can print
  a line that looks like the summary.

### Essential Design Decisions

- An ignored test counts as not run, so a filter that selects only ignored tests fails.
- The exploration-campaign filters use the same wrapper. They all matched already, but had the same
  gap.
- When deno itself fails, the wrapper returns deno's own exit code.
- `quality_filtered_test_test.ts` also fails when a test in either serial file is run by no filter,
  so a newly added test cannot be left out.

### Undiscoverable Facts

- Intent revalidation: review — reviewed Develop@d4c1677a0df7 — since 2026-12-30T00:28:03Z (issue
  opened) — 2 overlapping, 0 cited by an owner, 0 delivered by this issue. Classification:
  **actionable**. Commits `d4c1677` (#949) and `5269dfb` (#947) change how the Rust libraries are
  built and loaded, not the filters. The repository has no `INTENT.md`.
- `deno test` 2.9.9 writes filtered-out and ignored tests to the JUnit report as `<skipped/>`
  testcases. With no match it prints `0 passed | 0 failed | 7 filtered out` and exits 0.

## Evidence

This is a CI and shell change with no visual surface.

```mermaid
flowchart LR
    gates[quality.sh and quality.yml] --> wrapper[run_filtered_test.sh]
    wrapper --> deno[deno test --filter]
    deno -->|fails| code[deno's exit code]
    deno -->|passes| count{Any test ran?}
    count -->|yes| pass[Pass]
    count -->|no| fail[Fail, naming filter and file]
```

- The `--timeout` test was run for real through the wrapper, with `libneat_ai` built from the pinned
  NEAT-AI `v9.1.179` tag: `1 passed | 0 failed | 6 filtered out`. The other six filters for that
  file also ran one test each and passed.
- `actionlint` and ShellCheck (at CI's `warning` severity) report nothing on the changed files.
- `./quality.sh` was run once and **exited 1**. Formatting, bash syntax, Deno pin, lint, type check,
  the parallel unit tests (1556 passed) and all 12 filtered MNIST runs passed. Two example programs
  failed because of the container, in code this PR does not change:
  - Ockham Pruning: `This example needs the native scorer (rust_scorer)`. There is no NEAT-AI-scorer
    clone here.
  - MNIST Classification: `fetchDataset: failed to download … train-labels-idx1-ubyte.gz`. The
    container's proxy refuses `storage.googleapis.com` with a 403, and a second run failed the same
    way.

## Test Plan

- Added `quality_filtered_test_test.ts`: 13 passed.
  - Wrapper: a filter starting with dashes passes. A filter that matches nothing, selects only an
    ignored test, or matches nothing while the file prints a fake summary fails with `ran no test`.
    A failing test keeps deno's exit code and message. A missing or empty filter exits 2, and a run
    that writes no report exits 1.
  - Wiring, for `quality.sh` and the CI step: the real shell section is run against stand-in tests
    that carry the real test names. Every name must run, and renaming the last test of either file
    must fail the section.
- The six wiring tests failed against the unchanged `quality.sh` and `quality.yml`, with the wrapper
  script present. The missing name was `runMultiRunMnist reports argv --timeout on the outcome`.
- No existing test was changed. `.github/`, `quality_deno_test_reporter_test.ts`,
  `deno_config_exclude_test.ts`, `changelog_test.ts` and `bash_syntax_gate_test.ts` were run
  together with the new file: 199 passed.

Not checked: the two example programs above, and the change on a GitHub runner.
