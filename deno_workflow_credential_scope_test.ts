import { assert, assertEquals } from "@std/assert";
import { parse } from "@std/yaml";
import { isBotPush } from "./.github/workflow_test_utils.ts";

/**
 * Verify no write credential is persisted in the workspace while PR-controlled
 * code runs (Issue #678), and that the push App's secrets and its token reach
 * only the steps that write (Issue #962).
 *
 * Root cause: `actions/checkout` with `token:` writes the credential into
 * `.git/config`, where it stays readable for the whole job. The auto-bump
 * job then executes `bump-deps.sh` — a script taken from the PR branch —
 * so any same-repo PR author could read it back out with a single
 * `git config --get http.https://github.com/.extraheader`.
 *
 * The fix keeps the credential out of the workspace (`persist-credentials:
 * false`) and supplies it only to a dedicated push step that runs after
 * the PR-authored script has finished.
 *
 * These are "what" tests — the workflow YAML is the deliverable, so they
 * parse it and assert on its structure rather than grepping source text.
 */

const OUTDATED_PATH = ".github/workflows/deno-outdated.yml";
const SECURITY_PATH = ".github/workflows/deno-security-update.yml";

// deno-lint-ignore no-explicit-any
type Step = any;

function readWorkflow(path: string): Record<string, Step> {
  return parse(Deno.readTextFileSync(path)) as Record<string, Step>;
}

function stepsUsing(steps: Step[], needle: string): Step[] {
  return steps.filter((s) => typeof s.uses === "string" && s.uses.includes(needle));
}

function stepByName(steps: Step[], needle: string): Step {
  return steps.find((s) => typeof s.name === "string" && s.name.includes(needle));
}

/** Every secret reference reachable from a step (its `env` and its `run` body). */
function secretsInStep(step: Step): string {
  return JSON.stringify({ env: step.env ?? {}, run: step.run ?? "", with: step.with ?? {} });
}

/**
 * Every step of the workflow, across all jobs. Issue #747 split the push out
 * of `auto-bump` into its own `push-bump` job so PR code and the credential no longer
 * share a runner environment, so the #678 guarantees below are asserted over
 * the whole workflow rather than a single job.
 */
function allSteps(path: string): Step[] {
  const jobs = readWorkflow(path).jobs as Record<string, Step>;
  return Object.values(jobs).flatMap((job) => (job.steps ?? []) as Step[]);
}

function outdatedSteps(): Step[] {
  return allSteps(OUTDATED_PATH);
}

/** The job that commits and pushes the bump. */
function outdatedPushJob(): Step {
  const jobs = readWorkflow(OUTDATED_PATH).jobs as Record<string, Step>;
  return Object.values(jobs).find((job) => ((job.steps ?? []) as Step[]).some(isBotPush));
}

function securitySteps(): Step[] {
  return allSteps(SECURITY_PATH);
}

Deno.test("deno-outdated checkout does not persist a credential in the workspace", () => {
  const checkouts = stepsUsing(outdatedSteps(), "actions/checkout");
  assert(checkouts.length > 0, "Expected an actions/checkout step");
  for (const checkout of checkouts) {
    assertEquals(
      checkout.with["persist-credentials"],
      false,
      "checkout must not leave a credential in .git/config while PR code runs",
    );
    assertEquals(
      checkout.with.token,
      undefined,
      "checkout must not receive a token — it would be persisted for the whole job",
    );
  }
});

Deno.test("deno-outdated runs the PR-controlled bump script with no credential in scope", () => {
  const steps = outdatedSteps();
  const bump = steps.find((s: Step) => typeof s.run === "string" && s.run.includes("bump-deps.sh"));
  assert(bump, "Expected a step that runs bump-deps.sh");
  assert(
    !secretsInStep(bump).includes("ACTIONS_PUSH"),
    "The step executing PR-authored bump-deps.sh must have no push credential in scope",
  );
  assert(
    !String(bump.run).includes("git push"),
    "Pushing must happen in a separate, secret-bearing step after the PR script has finished",
  );
});

Deno.test("deno-outdated pushes from a dedicated step scoped to the push App", () => {
  const steps = outdatedSteps();
  const push = steps.find(isBotPush);
  assert(push, "Expected a dedicated push step");
  assertEquals(push.with["app-private-key"], "${{ secrets.ACTIONS_PUSH_APP_PRIVATE_KEY }}");
  assertEquals(push.with["push-pat"], undefined, "No long-lived PAT may back up the App (#962)");
  assert(
    !secretsInStep(push).includes("bump-deps.sh"),
    "The push step must not execute PR-authored code",
  );
});

// #747 moved the gate from the step to the job: the push now lives in its own
// `push-bump` job, whose job-level `if` reads the `pushed` output of the bump
// job. The guarantee is unchanged — no push happens without a bump.
Deno.test("deno-outdated push is gated on the bump having produced a commit", () => {
  const pushJob = outdatedPushJob();
  assert(pushJob, "Expected a job that pushes the bump commit");
  const push = (pushJob.steps as Step[]).find(isBotPush);
  const gate = String(pushJob.if ?? "") + String(push.if ?? "");
  assert(
    gate.includes("pushed"),
    `The push must only run when the bump reported a commit, got gate: ${gate}`,
  );
});

Deno.test("deno-security-update checkout does not persist a credential", () => {
  const checkouts = stepsUsing(securitySteps(), "actions/checkout");
  assert(checkouts.length > 0, "Expected an actions/checkout step");
  for (const checkout of checkouts) {
    assertEquals(
      checkout.with["persist-credentials"],
      false,
      "Same shape as deno-outdated: no credential left in .git/config",
    );
    assertEquals(checkout.with.token, undefined, "checkout must not receive a token");
  }
});

Deno.test("deno-security-update pushes the advisory branch from a token-scoped step", () => {
  const steps = securitySteps();
  const bump = steps.find((s: Step) =>
    typeof s.run === "string" && s.run.includes("bash bump-deps")
  );
  assert(bump, "Expected the fast-track bump step");
  assert(
    !secretsInStep(bump).includes("ACTIONS_PUSH") && !secretsInStep(bump).includes("app-token"),
    "The bump step must not carry the App's secrets or its token",
  );
  const push = stepByName(steps, "Push the advisory branch and open its pull request");
  assert(push, "Expected a dedicated push step");
  assertEquals(
    push.env.GH_TOKEN,
    "${{ steps.app-token.outputs.token }}",
    "The advisory branch push must still be a write-access event (#651)",
  );
});

Deno.test("the push App's secrets and token reach only the steps that write", () => {
  for (const steps of [outdatedSteps(), securitySteps()]) {
    for (const step of steps) {
      const surface = secretsInStep(step);
      if (surface.includes("secrets.")) {
        assert(
          isBotPush(step) || String(step.uses).startsWith("actions/create-github-app-token@"),
          `Only the push and mint steps may see the App's secrets, found in: ${step.name}`,
        );
      }
      if (surface.includes("outputs.token")) {
        assertEquals(step.name, "Push the advisory branch and open its pull request");
      }
    }
  }
});

Deno.test("the security-update PR step opens its PR with the App token", () => {
  const prStep = stepByName(securitySteps(), "Push the advisory branch and open its pull request");
  assert(prStep, "Expected the step that opens the security-update PR");
  assertEquals(prStep.env.GH_TOKEN, "${{ steps.app-token.outputs.token }}");
});
