## Summary

Before: CI installed whatever the newest Deno 2.x was at run time, because the shared
[`setup-deno-env`](../../../.github/actions/setup-deno-env/action.yml) action passed
`deno-version: v2.x`. Two runs of the same commit could use different Deno releases.

After: CI installs exactly Deno 2.9.9, read from [`.deno-version`](../../../.deno-version) at the
repository root, the same file hosts read. Moving to a new Deno is a one-line change. This is phase
0 ("freeze") of the Deno migration.

## What changed

### Added

- `.deno-version` holding `2.9.9`, and a `!.deno-version` exception in `.gitignore`, whose `.*` rule
  would otherwise ignore it.
- `unpinnedDenoSetups()` in `.github/workflow_test_utils.ts`, applied to every workflow and
  composite action by `.github/workflow_pin_policy_test.ts`.

### Changed

- `setup-deno-env` reads the release with `deno-version-file: .deno-version`. The setup-deno SHA pin
  is unchanged. It is the only setup-deno step in the repository, and every job that uses it checks
  out the repository first.

## Test Plan

- Red first: the new and updated tests failed 3 times on the unchanged action, then passed.
- `.github/setup_deno_env_action_test.ts`: the `v2.x` assertion is updated, not removed, and a new
  test checks every consumer job checks out before the action.
- `deno test -A .github/*_test.ts ./*_test.ts docs/archive_test.ts` with Deno 2.9.9: 303 passed, 1
  failed. The failure is the shellcheck gate (local ShellCheck 0.12.0 flags SC2337 in
  `mnist_classification/accuracy_milestone_watcher.sh`), and it fails the same way without this
  change.
