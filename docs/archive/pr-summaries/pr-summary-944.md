## Summary

From NEAT-AI 9.1.154 (stSoftwareAU/NEAT-AI#4553), `evolveDir`, `evolveDataSet`, `evolveRL`,
`scoreDir` and discovery stop with "NEAT-AI needs its Rust library" on a machine without
`libneat_ai`, and JSR does not carry it. This PR installs the library everywhere the examples run,
and moves the pin to that release.

- **Run scripts:** the new `common/ensure_neat_ai_library.sh` builds `libneat_ai` from a NEAT-AI
  clone beside this repository, or stops and says how to install it.
  `common/example_runner_preamble.sh` and `quality.sh` call it, and the examples may now read
  `NEAT_AI_LIB_PATH`.
- **CI:** `quality.yml` reads the NEAT-AI release from `deno.json`, builds the library once from
  that tag, and gives it to `unit-tests` and `examples` through `NEAT_AI_LIB_PATH`.
- **Docs:** `README.md` lists the library with the others. The Getting Started, Ockham Pruning and
  contributing pages name the extra clone.
- **Pin:** `@stsoftware/neat-ai` moves from 9.1.139 to 9.1.154.

Closes #944

## Spec

### Intent and Rationale

- The library and the pin move together, because the examples cannot evolve on the new release
  without the library.
- The steps that find, build and check a library moved out of
  `common/ensure_neat_ai_backpropagation.sh` into `common/ensure_native_library.sh`. Both libraries
  use that one function, so the rules are not copied.

### Essential Design Decisions

- The release is read in its own job, `neat-ai-release`. The job that compiles the library never
  checks out the pull request, for the CodeQL cache-poisoning reason already recorded at
  `training-library`.
- The pin must be one exact release (`x.y.z`). Anything else fails that job, so text from a pull
  request cannot reach the tag name or the job output.
- `NEAT_AI_LIB_PATH` may name the file or its folder, as NEAT-AI allows. The shared function now
  accepts a folder in `NEAT_AI_BACKPROP_LIB_PATH` too. Both are exported as the file.
- On a developer's machine the library comes from whatever version the NEAT-AI clone holds, as for
  the training library. NEAT-AI itself refuses a library with a different interface version.

### Undiscoverable Facts

- Intent revalidation: review — reviewed Develop@e1738ad542d5 — since 2026-12-29T00:46:14Z (issue
  opened) — 1 overlapping, 0 cited by an owner, 0 delivered by this issue — INCOMPLETE:
  `quality.yml` and `scripts/runlib.sh` were not checked. Classification: **actionable**. #945, the
  only commit on `Develop` since the issue was opened, changes the secret scan and moves the pin to
  9.1.139. It does not touch `quality.yml`. `scripts/runlib.sh` is NEAT-AI's file.
- The issue expected the change in 9.1.139. It was released in 9.1.154 instead, so the 9.1.139 on
  `Develop` predates it.
- `scripts/mnist_holdout_score.ts` has its own permission list and was left alone. Loading and
  activating a creature under that list works on 9.1.154 without the library.

## Evidence

This is a script, CI and documentation change, with no visual surface.

```mermaid
flowchart LR
    pin[deno.json pin] --> release[neat-ai-release<br/>reads x.y.z]
    release --> build[neat-ai-library<br/>builds tag vx.y.z once]
    build -->|artefact| unit[unit-tests]
    build -->|artefact| examples[examples]
    clone[NEAT-AI clone] -->|scripts/runlib.sh| helper[ensure_neat_ai_library.sh]
    helper -->|NEAT_AI_LIB_PATH| run[every run.sh and quality.sh]
```

- **The need is real:** on 9.1.154 without the library, `evolveDataSet` stopped with "NEAT-AI needs
  its Rust library, libneat_ai.so, and it is in none of: …".
- **The real install works:** `./getting_started/run.sh` ran with only fresh NEAT-AI (v9.1.154) and
  NEAT-AI-Backpropagation clones beside the repository and an empty `CARGO_HOME`. It built and
  installed both libraries, loaded them and got 4 of 4 answers right.
- **`./quality.sh` ran once and exited 1.** Formatting, syntax, lint, type check, the unit tests
  (1537 passed, 0 failed) and 21 of 24 example runs passed. The other three:
  - **Ockham Pruning** failed because the NEAT-AI-Ockham and NEAT-AI-scorer clones were absent. It
    passed when run again with both programs built.
  - **MNIST** could not download its dataset: this container's proxy answers 403 for
    `storage.googleapis.com`. The MNIST `evolveDir` integration tests passed.
  - **CRISPR** fails at random, and did so before this change: 2 of 12 runs failed on 9.1.139 and 1
    of 12 on 9.1.154. Filed as #946.

## Test Plan

- **Added `common/ensure_neat_ai_library_test.ts`** (12 tests). They run the helper in a throw-away
  folder: library missing, installed, built from a clone, failed build, clone without `runlib.sh`,
  only the training library present, and `NEAT_AI_LIB_PATH` naming a file, a folder, a folder
  without the library and a missing path. Two more go through the runner preamble: the example can
  read the path, and it does not start when only `libneat_ai` is missing.
- **Added to `.github/quality_workflow_test.ts`** (5 tests): the library is built once and shared;
  it is built from the release tag, with no pull-request checkout or cache in that job; and the step
  that reads the pin is run against the real `deno.json`, six refused pins and a missing import.
- **Edited `.github/quality_workflow_test.ts`:** the job list and the permitted `needs` gain the two
  new jobs, which #944 requires. The training-library test keeps its checks, now in a helper shared
  with the new library, and also checks that the path names the downloaded file.
- **Edited `common/ensure_neat_ai_backpropagation_test.ts`:** all 8 tests keep their names and
  assertions. Their set-up moved to `common/native_library_fixture.ts`. The two preamble tests also
  install a stand-in `libneat_ai`, so only the training library decides the result.
- **Not checked:** the new CI jobs have not run on GitHub yet, and nothing was run on macOS or bash
  3.2.
