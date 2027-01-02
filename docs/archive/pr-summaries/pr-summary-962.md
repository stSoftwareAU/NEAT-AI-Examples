## Summary

The three CI workflows that write to this repository no longer use the organisation's shared
`ACTIONS_PUSH` token. They use a GitHub App token that is minted on each run, covers this repository
alone and expires within an hour. With something to push and no App, the job fails and nothing is
pushed.

- **`deno-outdated.yml`:** `bot-push` gets only the App's secrets. A new last step says which
  secrets a failed push needs.
- **`deno-security-update.yml`:** split in two. The job that audits and patches holds no secret. A
  second job on a fresh runner takes only the two manifests, mints the token, pushes the branch and
  opens the pull request.
- **`deno-pin-sync.yml`:** the pinned NEAT-AI-core workflow falls back to `GITHUB_TOKEN` without the
  App, so it is now called only when both App secrets are set. Otherwise a read-only job compares
  the two pin files with core and fails if one is stale.
- **Tests and docs:** a policy test holds every workflow and local action to these rules, and a
  second test file runs the real step scripts. README has a new "Bot push credentials" section.

> [!WARNING]
> **The push App is not set up for this repository yet.** No required check depends on it. Until it
> exists, `push-bump` fails on a pull request whose dependencies need a bump, a security patch is
> not raised, and a stale Deno pin fails "Deno Pin Sync".
>
> Owner step: install the push App on NEAT-AI-Examples with **Contents** and **Pull requests** read
> and write, and store `ACTIONS_PUSH_APP_CLIENT_ID` and `ACTIONS_PUSH_APP_PRIVATE_KEY` as Actions
> secrets this repository can see. Until then, `./bump-deps.sh` and a normal push do the same work.

Part of #962

## Owner approval needed: secret reads

This PR adds two steps that read a stored secret. Only the owner can approve them, out of band.

| Job                                                 | Reads                                                           | Why it needs the secret                                                                                                                                                                                                    |
| --------------------------------------------------- | --------------------------------------------------------------- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| `deno-security-update.yml`, job `open-pull-request` | `ACTIONS_PUSH_APP_CLIENT_ID` and `ACTIONS_PUSH_APP_PRIVATE_KEY` | Mints the token that pushes the advisory branch and opens its pull request. `GITHUB_TOKEN` cannot do this job: the checks on a pull request it opens wait for approval (#651).                                             |
| `deno-pin-sync.yml`, job `push-credentials`         | Only whether both of those secrets are set                      | Decides whether core's workflow is called. Called without the App, it pushes with `GITHUB_TOKEN`, which #962 rules out. `GITHUB_TOKEN` cannot say whether a secret is set. The step gets `true` or `false`, never a value. |

The base branch already names both secrets, in `deno-outdated.yml` and `deno-pin-sync.yml`.

## Spec

### Intent and Rationale

- A leaked `ACTIONS_PUSH` reaches the whole organisation and does not expire.
- `GITHUB_TOKEN` cannot replace it: a push made with it leaves the pull request's checks waiting for
  approval (#651). An App's push starts them.
- `bot-push` already mints a narrow token, so its caller changes and its logic is not copied. It
  only adds to a branch that exists, so the security update keeps its own push.

### Essential Design Decisions

- The pin-sync gate reads only whether both secrets are set. It does not fail every pull request
  while the App is missing, only one whose pin files are stale or cannot be compared.
- That comparison repeats a few read-only lines of core's workflow. Calling core instead would allow
  the `GITHUB_TOKEN` push. It goes away with the gate once stSoftwareAU/NEAT-AI-core#1161 ships.
- A stale pin on a run Dependabot started only warns, as `bot-push` does, because GitHub gives those
  runs no Actions secrets.
- The second security job checks out the exact commit that was patched, so a Develop that moved on
  is not reverted.
- That job names its commit's author and committer in the step's `env:` rows, not with `git config`,
  whose key names the egress scan reads as hosts.

### Undiscoverable Facts

- Intent revalidation: review — reviewed Develop@61eafec7a5b9 — since 2027-01-01T07:26:29Z (issue
  opened) — 1 overlapping, 0 cited by an owner, 0 delivered by this issue. Classification:
  **actionable**. The overlapping commit (#958) added the Ubuntu package check before privileged
  jobs; it is kept, and the new secret-bearing job has it too.
- The organisation shares `ACTIONS_PUSH`, `CODECOV_TOKEN` and `GITLEAKS_LICENSE` with this
  repository, which has no secrets of its own. Only names were listed.
- stSoftwareAU/NEAT-AI#4693 fails its gate on every pull request while the App is missing, and its
  automatic repair gave up on that check. This gate avoids that.
- When core's pin moves past NEAT-AI-core#1161, core no longer declares the `ACTIONS_PUSH` secret.
  This caller already stopped passing it, so that bump will not be rejected for it.

## Evidence

CI configuration, tests and documentation only: no visual surface.

```mermaid
flowchart LR
    A["security-update<br/>no secret"] -- "two manifests" --> O["open-pull-request"]
    B["auto-bump<br/>no secret"] -- "two manifests" --> P["push-bump"]
    O --> M{"App token minted?"}
    P --> M
    M -- yes --> K["Push or pull request,<br/>checks start"]
    M -- no --> F["Job fails,<br/>nothing pushed"]
    G{"deno-pin-sync:<br/>App secrets set?"} -- yes --> S["Core's sync"]
    G -- no --> C["Compare the pin files:<br/>stale fails"]
```

- **Before and after:** against the old workflows the new tests gave 13 failures, including
  `push-bump … reads ACTIONS_PUSH` and `deno-pin-sync … reads ACTIONS_PUSH`. All pass now.
- **Fails closed:** the `bot-push` script at the commit this repository pins was run by hand with no
  App token and with `GITHUB_TOKEN` and `GH_TOKEN` set in the environment. It printed
  `No push
  credential`, exited 1 and pushed nothing. As `dependabot[bot]` it warned, exited 0 and
  pushed nothing.
- **Linters:** `actionlint` reports nothing on the three workflows. Semgrep runs in CI.
- **Issues cited:**
  `#651: CI checks stuck awaiting approval after auto-bump bot pushes to PR
  branches`;
  `NEAT-AI-core#1161: Migrate routine CI/CD writers to repository-scoped short-lived
  credentials`
  (open).

**Quality gate: not completed.** `./quality.sh` was not run to the end. Format and lint passed, as
did the type check of `.github/bot_writer_steps_test.ts`. The 11 workflow and policy test files that
cover this change passed: 156 passed, 0 failed. The whole parallel unit-test stage cannot pass in a
container without `libneat_ai.so`, which its NEAT-AI tests need; CI runs it.

<!-- vibe-quality-gate-skipped reason="the container has no libneat_ai.so; the checks that ran are listed above" -->

**Not checked:** a live token, push or pull request, which need the App.

## Acceptance Criteria

<!-- vibe-spec-review inputs="diff+issue-body" -->

- **met** — Automated tests/static workflow validation demonstrate preserved routine trigger and
  downstream check semantics — evidence:
  `.github/workflow_credential_policy_test.ts::an App push or pull request starts every required check`
  and `.github/deno_security_update_workflow_test.ts` — reviewer: met
- **partial** — minimum job rights — evidence: `deno_workflow_permission_scope_test.ts` and
  `.github/workflow_credential_policy.ts` — reviewer: met — reason: blocked:
  stSoftwareAU/NEAT-AI-core#1161 — the job that calls core's pin sync must still grant
  `contents: write`, because core's workflow asks for it at the pinned commit and on `Develop`; the
  reviewer accepted this as the least GitHub allows. The fix, stSoftwareAU/NEAT-AI-core#1170, asks
  only for `contents: read` but is open and waiting for an owner. Once it is merged, move the pin
  past it and lower this grant to `read`
- **met** — successful scoped credential handling — evidence:
  `.github/bot_writer_steps_test.ts::the security update pushes only the manifests and opens its pull request`
  — reviewer: met
- **met** — a visible failure without ambient fallback when credentials are unavailable — evidence:
  `.github/bot_writer_steps_test.ts::pin sync without the App fails a stale copy and names the secrets`
  and `.github/workflow_credential_policy_test.ts` — reviewer: met
- **met** — The default-branch workflow definitions no longer depend on shared-credential paths for
  routine operation — evidence:
  `.github/workflow_credential_policy_test.ts::no committed workflow or composite action breaks the credential policy`
  — reviewer: met
- **met** — obsolete legacy wiring is removed — evidence: `.github/workflows/deno-outdated.yml`,
  `.github/workflows/deno-pin-sync.yml`, `.github/workflows/deno-security-update.yml` — reviewer:
  met
- **met** — Normal checks continue to run automatically — evidence:
  `.github/workflow_credential_policy_test.ts::an App push or pull request starts every required check`
  — reviewer: met
- **met** — Add focused documentation if necessary — evidence: `README.md`, `SECURITY.md` —
  reviewer: met

## Standards Review

<!-- vibe-standards-review inputs="diff+CODING-STANDARDS.md" -->

- **violation** — an edited expectation must still go red without its guard: removing the push's
  credential helper left every test green — evidence: `.github/bot_writer_steps_test.ts:239` —
  reason: fixed in this diff
- **violation** — a stub mirrors the real callee: the `gh` stub accepted any call — evidence:
  `.github/bot_writer_steps_test.ts:205` — reason: fixed in this diff
- **violation** — a workflow behaviour change extends the validator: nothing checked how the
  pin-sync gate decides — evidence: `.github/workflow_credential_policy.ts:279` — reason: fixed in
  this diff
- **violation** — the same rule: the security update's hand-off between jobs was untested —
  evidence: `.github/workflows/deno-security-update.yml:147` — reason: fixed in this diff
- **violation** — a doc claim must match the code: the diagram said the secret-bearing job runs no
  repository scripts — evidence: `README.md:809` — reason: fixed in this diff
- **violation** — a doc claim must match the code: "fails only when a pin file is stale" — evidence:
  `README.md:841` — reason: fixed in this diff
- **clean** — secrets, token scope, action pins, strict mode, fail-loud behaviour, test isolation,
  macOS portability, dummy and "how" tests, Commit Safety, Australian English; of the rules enforced
  by review, AGENTS.md's no-warm-start policy is not engaged

The line numbers are where the reviewer saw each fault, before the fixes. Worst on the Spec axis:
the `contents: write` grant above. Worst on the Standards axis: the unprotected credential helper.

## Test Plan

New:

- `.github/workflow_credential_policy_test.ts` checks every workflow and composite action. Broken
  fixtures for each rule assert the exact finding, and look-alikes must give none. It reported the
  three writer workflows on the base branch and reports nothing at the head.
- `.github/bot_writer_steps_test.ts` runs the workflows' real scripts: the pin-sync gate and
  comparison, both manifest copies, the bump's outputs, and the push to a local repository. There
  git's own credential lookup must return the App token, the commit must carry the Actions bot as
  author and committer, hooks stay off, and a failed push opens no pull request.
- `workflow_secret_job_isolation_test.ts::the security update hands the patch between jobs as an artefact`.

Each of these was broken once and went red: the push's credential helper, the gate's `&&`, the
`patched` job output, and a commit identity row.

Existing tests changed. The obsolete behaviour is the shared token, which the issue retires ("no
longer depend on shared-credential paths"):

- `deno_workflow_push_credential_test.ts`, `deno_workflow_credential_scope_test.ts` and
  `.github/deno_outdated_workflow_test.ts` required `push-pat` to be `ACTIONS_PUSH`. They now
  require the two App inputs and no `push-pat`. The refusal of a `GITHUB_TOKEN` fallback is
  unchanged.
- The first two also required `ACTIONS_PUSH` on the security update's push and pull request steps.
  They now require exactly the minted token on the one step that does both.
- The checkout checks covered the first checkout only and now cover every one.
- `.github/deno_security_update_workflow_test.ts` now holds both jobs to `ubuntu-latest` and to the
  read-only workflow permissions.
- `workflow_secret_job_isolation_test.ts` now covers the security update too. Its "runs pull request
  code" marker ignores a file name inside a plain quoted `echo` or `--body` message.
- `deno_workflow_permission_scope_test.ts` and `codeowners_test.ts`: messages and comments only.

What was skipped or remains a risk: the gate stages and the live App run named under Evidence.
