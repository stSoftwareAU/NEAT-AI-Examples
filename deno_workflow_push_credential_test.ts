import { assert, assertEquals } from "@std/assert";
import { parse } from "@std/yaml";
import { isBotPush } from "./.github/workflow_test_utils.ts";

/**
 * Verify the auto-bump and security-update workflows write with the push App's
 * token rather than `GITHUB_TOKEN` (Issues #651, #962).
 *
 * Root cause of #651: a `GITHUB_TOKEN` push is attributed to
 * `github-actions[bot]`, which has no write access, so GitHub holds the
 * resulting `pull_request` check runs in `action_required` state until a
 * maintainer clicks "Approve and run". An App push starts the `synchronize`
 * runs automatically.
 *
 * These are "what" tests — the workflow YAML is the deliverable, so they
 * parse it and assert on its structure rather than grepping source text.
 */

const OUTDATED_PATH = ".github/workflows/deno-outdated.yml";
const SECURITY_PATH = ".github/workflows/deno-security-update.yml";

// deno-lint-ignore no-explicit-any
function readWorkflow(path: string): any {
  return parse(Deno.readTextFileSync(path));
}

// Issue #747 split the auto-bump push into its own `push-bump` job, so the
// #651/#678 assertions below look across every job of the workflow.
// deno-lint-ignore no-explicit-any
function allSteps(wf: any): any[] {
  // deno-lint-ignore no-explicit-any
  return Object.values(wf.jobs as Record<string, any>).flatMap((job) => job.steps ?? []);
}

// deno-lint-ignore no-explicit-any
function stepByName(steps: any[], needle: string): any {
  return steps.find((s) => typeof s.name === "string" && s.name.includes(needle));
}

// Issue #678 keeps the credential out of `actions/checkout`; #962 replaced the
// PAT with a token `bot-push` mints from the push App. The #651 guarantee is
// unchanged: the push is never a GITHUB_TOKEN one.
Deno.test("deno-outdated pushes the bump commit with the push App", () => {
  const wf = readWorkflow(OUTDATED_PATH);
  const steps = allSteps(wf);
  const push = steps.find(isBotPush);
  assert(push, "Expected a step that pushes the bump commit");
  assertEquals(push.with["app-client-id"], "${{ secrets.ACTIONS_PUSH_APP_CLIENT_ID }}");
  assertEquals(push.with["app-private-key"], "${{ secrets.ACTIONS_PUSH_APP_PRIVATE_KEY }}");
  assertEquals(push.with["push-pat"], undefined, "No long-lived PAT may back up the App (#962)");
  assertEquals(
    push.with["allow-github-token"],
    "false",
    "The push must not fall back to GITHUB_TOKEN — that push is what stalls the checks",
  );
});

Deno.test("deno-outdated drops the unreliable re-dispatch workaround", () => {
  const wf = readWorkflow(OUTDATED_PATH);
  const steps = allSteps(wf);
  assertEquals(
    stepByName(steps, "Re-dispatch required checks"),
    undefined,
    "The workflow_dispatch re-dispatch step must be removed — an App push triggers checks directly",
  );
});

// Issue #679 narrowed the GITHUB_TOKEN grant further. The #651 push moved
// off GITHUB_TOKEN, so `contents: write` was never
// exercised by any step and is now `contents: read`. The original intent of
// this test — no `actions: write` after the re-dispatch step was removed —
// is unchanged; the contents assertion tracks the least-privilege grant.
// Least-privilege coverage lives in deno_workflow_permission_scope_test.ts.
Deno.test("deno-outdated no longer requests actions: write", () => {
  const wf = readWorkflow(OUTDATED_PATH);
  const perms = wf.permissions;
  assertEquals(
    perms.contents,
    "read",
    "The bump commit is pushed with the App's token, so GITHUB_TOKEN needs read only (#679)",
  );
  assert(
    !("actions" in perms),
    "actions: write was only needed for the removed re-dispatch step",
  );
});

Deno.test("deno-outdated keeps the same-repo fork guard", () => {
  const wf = readWorkflow(OUTDATED_PATH);
  const guard = String(wf.jobs["auto-bump"].if);
  assert(
    guard.includes("github.event.pull_request.head.repo.full_name == github.repository"),
    "Fork PRs must stay excluded so external contributions still require approval",
  );
});

// The advisory branch and its PR are raised by one step of `open-pull-request`.
function raiseStep() {
  const step = stepByName(
    readWorkflow(SECURITY_PATH).jobs["open-pull-request"].steps,
    "Push the advisory branch and open its pull request",
  );
  assert(step, "Expected the step that pushes the branch and opens the PR");
  return step;
}

Deno.test("deno-security-update pushes the advisory branch with the App token", () => {
  const push = raiseStep();
  assertEquals(push.env.GH_TOKEN, "${{ steps.app-token.outputs.token }}");
  assert(/\bpush origin\b/.test(push.run), "Expected the step to push the advisory branch");
  assert(
    !(JSON.stringify(push.env) + push.run).includes("GITHUB_TOKEN"),
    "The push must not use GITHUB_TOKEN — the advisory branch push must trigger checks",
  );
});

Deno.test("deno-security-update opens its PR with the App token", () => {
  const prStep = raiseStep();
  assert(prStep.run.includes("gh pr create"), "Expected the step to open the PR");
  assertEquals(prStep.env.GH_TOKEN, "${{ steps.app-token.outputs.token }}");
});
