// Tests for .github/workflows/semgrep.yml (Issue #555)
//
// The scan is NEAT-AI-core's shared action (NEAT-AI-core#1106), so the
// Semgrep version, its image pin, the rule set and failing on a crashed
// scan are core's, and core tests them. These tests hold what is left to
// this workflow:
//   * it runs that action, on the tree its own checkout step left,
//   * the job sets no container of its own,
//   * the workflow runs on `ubuntu-latest` with read-only `contents`
//     permission, and
//   * it keeps `SEMGREP_APP_TOKEN` out of scope, because `semgrep ci`
//     refuses `--config` when that token is set.
//
// The 40-character SHA-pin policy for `uses:` is asserted for every
// workflow at once in `workflow_pin_policy_test.ts` (Issue #744).

import { assert, assertEquals, assertExists } from "@std/assert";
import { loadWorkflow } from "./workflow_test_utils.ts";

const WORKFLOW = "semgrep.yml";

Deno.test("semgrep workflow — file exists and parses as YAML", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  assertExists(wf, "workflow YAML must parse to an object");
  assertExists(wf.jobs, "workflow must declare at least one job");
});

Deno.test("semgrep workflow — runs on ubuntu-latest with read-only contents", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const perms = wf.permissions as Record<string, string> | undefined;
  assertExists(perms, "workflow must declare an explicit permissions block");
  assertEquals(
    perms.contents,
    "read",
    "semgrep only needs to read repository contents",
  );
  const jobs = wf.jobs as Record<string, Record<string, unknown>>;
  const jobKey = Object.keys(jobs)[0];
  assertEquals(
    jobs[jobKey]["runs-on"],
    "ubuntu-latest",
    `job '${jobKey}' must run on ubuntu-latest`,
  );
});

Deno.test("semgrep workflow — keeps SEMGREP_APP_TOKEN out of scope", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  assert(
    !JSON.stringify(wf).includes("SEMGREP_APP_TOKEN"),
    "`semgrep ci` refuses `--config` when SEMGREP_APP_TOKEN is set, so the scan would stop",
  );
});

Deno.test("semgrep workflow — runs core's shared scan on its own checkout", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const jobs = wf.jobs as Record<string, {
    container?: unknown;
    steps?: Array<{ uses?: string; with?: Record<string, unknown> }>;
  }>;
  const steps = jobs.semgrep.steps ?? [];
  const uses = steps.map((step) => (step.uses ?? "").split("@")[0]);
  assertEquals(uses, [
    "actions/checkout",
    "stSoftwareAU/NEAT-AI-core/.github/actions/semgrep",
  ]);
  assertEquals(
    steps[1].with?.checkout,
    "false",
    "a second checkout would replace the ref this workflow chose to scan",
  );
  assertEquals(
    jobs.semgrep.container,
    undefined,
    "the runner pulls a job container before any step, so a Docker Hub outage would fail the scan",
  );
});
