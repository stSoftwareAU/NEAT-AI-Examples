// Tests for .github/workflows/markdown-lint.yml (Issue #435, #808).
//
// The Markdown Lint workflow must trigger on every pull request against
// any base branch, including bases containing a `/` — the single-`*`
// glob does not match `/`, which is the bug reported in Issue #435.
//
// It must NOT re-run on push to the default branch (`Develop`): the pull
// request run has already linted that content, so the post-merge run is a
// duplicate (Issue #808).
//
// The lint itself is NEAT-AI-core's SHA-pinned composite action
// (NEAT-AI-core#1079).

import { assert, assertEquals, assertExists } from "@std/assert";
import {
  loadWorkflow,
  npmInstallsRunningLifecycleScripts,
  triggers,
  type Workflow,
} from "./workflow_test_utils.ts";

const WORKFLOW = "markdown-lint.yml";

/** Every step of every job in the workflow. */
function allSteps(wf: Workflow): Array<Record<string, unknown>> {
  const jobs = wf.jobs as Record<string, Record<string, unknown>>;
  return Object.values(jobs).flatMap((job) => (job.steps ?? []) as Array<Record<string, unknown>>);
}

// Business-logic change (Issue #808): this workflow is a PR gate, so it
// no longer runs on push to the default branch. The previous test here
// asserted the opposite (`push.branches` must include `Develop`); the
// post-merge run was a duplicate of the run that already gated the PR,
// burning CI minutes and able to leave a red tick on `Develop` for a
// check that had already passed. The assertion is inverted rather than
// deleted so the trigger stays pinned in both directions.
Deno.test("markdown-lint workflow — does not re-run on push to Develop", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const t = triggers(wf);
  assertExists(t, "workflow must declare triggers");
  const push = t.push as { branches?: string[] } | undefined;
  if (push === undefined || push === null) return; // no push trigger at all — the expected shape.
  const branches = push.branches ?? [];
  assert(
    !branches.includes("Develop") && !branches.includes("**") && !branches.includes("*"),
    `push must not reach the default branch 'Develop' — the PR run already gated it ` +
      `(got ${JSON.stringify(branches)}). See Issue #808.`,
  );
});

Deno.test("markdown-lint workflow — triggers on pull_request to any branch", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const t = triggers(wf);
  const pr = t.pull_request as { branches?: string[] } | undefined;
  assertExists(pr, "workflow must trigger on pull_request");
  assertExists(pr.branches, "pull_request trigger must declare branches");
  assert(
    pr.branches.includes("*") || pr.branches.includes("**"),
    `pull_request must run for PRs against any branch (got ${JSON.stringify(pr.branches)})`,
  );
});

// NEAT-AI-core#1079 — the family's one Markdown lint lives in NEAT-AI-core's
// composite action, which pins an exact markdownlint-cli2 (the Issue #442
// contract) and installs it with `--ignore-scripts` (the Issue #849
// contract). The job must call that action exactly once, pinned to a
// 40-character commit SHA (any SHA, so moving the lint forward does not break
// this test), and must not install markdownlint-cli2 itself, so no second,
// unmanaged copy of the pin can drift from core's.
const CORE_MARKDOWN_LINT =
  /^stSoftwareAU\/NEAT-AI-core\/\.github\/actions\/markdown-lint@[0-9a-f]{40}$/;

function markdownlintSteps(wf: Workflow): Array<Record<string, unknown>> {
  const jobs = wf.jobs as Record<string, Record<string, unknown>>;
  assertExists(jobs.markdownlint, "workflow must keep the `markdownlint` job");
  return (jobs.markdownlint.steps ?? []) as Array<Record<string, unknown>>;
}

Deno.test("markdown-lint workflow — runs NEAT-AI-core's action once, SHA-pinned (NEAT-AI-core#1079)", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const coreSteps = markdownlintSteps(wf).filter((s) =>
    typeof s.uses === "string" && s.uses.includes("NEAT-AI-core/.github/actions/markdown-lint")
  );
  assertEquals(coreSteps.length, 1, "markdownlint must call core's Markdown lint action once");
  const uses = String(coreSteps[0].uses);
  assert(
    CORE_MARKDOWN_LINT.test(uses),
    `core's Markdown lint action must be pinned to a 40-character commit SHA (got: ${uses})`,
  );
});

Deno.test("markdown-lint workflow — checks out once, with core's checkout off (NEAT-AI-core#1079)", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const steps = markdownlintSteps(wf);
  const checkouts = steps.filter((s) =>
    typeof s.uses === "string" && s.uses.includes("actions/checkout")
  );
  assertEquals(checkouts.length, 1, "markdownlint must check out the repository itself once");
  const ref = ((checkouts[0].with ?? {}) as Record<string, unknown>).ref;
  assertEquals(
    ref,
    "${{ inputs.pr_head_ref || github.ref }}",
    "the checkout must honour pr_head_ref so a workflow_dispatch re-run lints the PR head",
  );
  const core = steps.find((s) => typeof s.uses === "string" && CORE_MARKDOWN_LINT.test(s.uses));
  assertExists(core, "markdownlint must call core's SHA-pinned Markdown lint action");
  assertEquals(
    ((core.with ?? {}) as Record<string, unknown>).checkout,
    "false",
    "core's action must not check out again over the pr_head_ref checkout",
  );
});

Deno.test("markdown-lint workflow — installs no markdownlint-cli2 itself (NEAT-AI-core#1079)", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  for (const step of allSteps(wf)) {
    const run = String(step.run ?? "");
    assert(
      !run.includes("markdownlint-cli2"),
      `step "${step.name}" installs or runs markdownlint-cli2; leave that to core's action ` +
        `so the family has one pin (got: ${run.trim()})`,
    );
  }
  assertEquals(
    npmInstallsRunningLifecycleScripts(wf),
    [],
    "no step in the workflow may install or execute an npm package with lifecycle scripts enabled",
  );
});

// Issue #814: `actions/checkout` writes the job's `GITHUB_TOKEN` into
// `.git/config` as an auth header unless `persist-credentials: false` is set.
// The `markdownlint` job only reads the checked-out Markdown — it never pushes
// and fetches no private submodule — so the persisted credential buys nothing
// and any later step (a compromised npm package installed by core's action, an
// injected script) could read it back and act as the token.
Deno.test("markdown-lint workflow — checkout does not persist a credential in the workspace", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const checkouts = allSteps(wf).filter((s) =>
    typeof s.uses === "string" && s.uses.includes("actions/checkout")
  );
  assert(checkouts.length > 0, "expected at least one actions/checkout step");
  for (const step of checkouts) {
    const withBlock = (step.with ?? {}) as Record<string, unknown>;
    assertEquals(
      withBlock["persist-credentials"],
      false,
      `checkout step "${step.name}" must set persist-credentials: false — the job never ` +
        `pushes, so the GITHUB_TOKEN must not be left readable in .git/config`,
    );
  }
});

Deno.test("markdown-lint workflow — no step pushes back to the repository", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  for (const step of allSteps(wf)) {
    const run = String(step.run ?? "");
    assert(
      !/\bgit\s+push\b/.test(run),
      `step "${step.name}" pushes to the repository; dropping the persisted checkout ` +
        `credential would break it — re-assess the #814 fix before allowing this`,
    );
  }
});
