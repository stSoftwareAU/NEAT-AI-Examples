## Summary

Before: this repository checked its Deno pin with its own tests, the "deno pin" tests in
[`.github/workflow_pin_policy_test.ts`](../../../.github/workflow_pin_policy_test.ts), their
`unpinnedDenoSetups()` helper and a pin test in
[`.github/setup_deno_env_action_test.ts`](../../../.github/setup_deno_env_action_test.ts). Each
NEAT-AI family repository wrote the same rules again, so they could drift.

After: the check is NEAT-AI-core's canonical
[`scripts/check-deno-pin.sh`](../../../scripts/check-deno-pin.sh), copied here byte-for-byte and run
by [`quality.sh`](../../../quality.sh). A Deno upgrade or a change to the rules is made once, in
NEAT-AI-core (NEAT-AI-core#1059).

## What changed

### Added

- `scripts/check-deno-pin.sh`, a byte-for-byte copy of NEAT-AI-core's checker (mode 755).
  `.deno-version` already matched core's `2.9.9`.
- A "Deno Pin" step in `quality.sh`, ahead of linting.
- A "Deno pin" section and flowchart step in the README's Quality Check, a line in CONTRIBUTING, and
  an entry in the AGENTS.md file map.

### Removed

- The three "deno pin" tests in `workflow_pin_policy_test.ts`, the `unpinnedDenoSetups()` helper and
  the `DENO_VERSION_FILE` constant in `workflow_test_utils.ts`. The checker enforces the same rules,
  plus checkout before setup-deno.
- The pin assertions in `setup_deno_env_action_test.ts`. Its check that the Deno install is never
  gated on `install-deps` stays, because the checker does not cover it.

### Not in this commit

- `.github/workflows/deno-pin-sync.yml`, the caller of NEAT-AI-core's reusable sync workflow. This
  connection cannot push workflow files, so the file is in the PR description for a maintainer to
  commit.

## Test Plan

- With the caller workflow present locally, `./scripts/check-deno-pin.sh` prints `steps=1` and exits
  0.
- `deno test -A .github/ ./*_test.ts docs/` with Deno 2.9.9: everything passes except the ShellCheck
  gate, which also fails on `Develop` (local ShellCheck 0.12.0 flags SC2337 in
  `mnist_classification/accuracy_milestone_watcher.sh`).
- The workflow pin policy accepts the caller's `@Develop` reusable-workflow reference unchanged,
  because it sweeps step-level `uses:` only.
- `deno fmt --check`, `deno lint`, `deno check` and markdownlint pass on the changed files;
  `shellcheck` and `bash -n` pass on the new script.
