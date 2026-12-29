// Tests for .github/workflows/gitleaks.yml (Issues #423, #681). The scan itself
// and its download are tested in NEAT-AI-core (NEAT-AI-core#1116).
//
// Hardening: the workflow must NOT interpolate `${{ ... }}` expressions
// directly into `run:` shell scripts. Untrusted values must be passed
// through an `env:` mapping so the runner exports them as ordinary
// shell variables, avoiding any chance of shell-injection via crafted
// expression values.
//
// Strict mode (Issue #681): GitHub's default shell for `run:` is
// `bash -e {0}` — `errexit` only. Every multi-line `run:` block must open
// with `set -euo pipefail` so an unset variable fails loudly instead of
// expanding to an empty string, and a failure anywhere in a pipeline is
// not masked by the exit status of its last command.

import { assert, assertEquals } from "@std/assert";
import { loadWorkflow, type Workflow } from "./workflow_test_utils.ts";

const WORKFLOW = "gitleaks.yml";

function allSteps(wf: Workflow): Array<Record<string, unknown>> {
  const jobs = wf.jobs as Record<string, Record<string, unknown>>;
  const steps: Array<Record<string, unknown>> = [];
  for (const job of Object.values(jobs)) {
    const js = (job.steps ?? []) as Array<Record<string, unknown>>;
    steps.push(...js);
  }
  return steps;
}

// Issue #813: `actions/checkout` writes the job's `GITHUB_TOKEN` into
// `.git/config` as an auth header unless `persist-credentials: false` is set.
// This job only reads history — it never pushes
// and fetches no private submodule — so the persisted credential buys nothing
// and any later step, including a substituted binary, could read it back.
Deno.test("gitleaks workflow — checkout does not persist a credential in the workspace", async () => {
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

Deno.test("gitleaks workflow — no step pushes back to the repository", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  for (const step of allSteps(wf)) {
    const run = String(step.run ?? "");
    assert(
      !/\bgit\s+push\b/.test(run),
      `step "${step.name}" pushes to the repository; dropping the persisted checkout ` +
        `credential would break it — re-assess the #813 fix before allowing this`,
    );
  }
});

Deno.test("gitleaks workflow — no run: step interpolates ${{ ... }} directly", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const steps = allSteps(wf);
  for (const step of steps) {
    const run = step.run;
    if (typeof run !== "string") continue;
    assert(
      !/\$\{\{[^}]+\}\}/.test(run),
      `run: in step "${step.name}" must not interpolate \${{ ... }} directly; pass via env: instead. Got:\n${run}`,
    );
  }
});

Deno.test("gitleaks workflow — scans with core's action from the pull request's base", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const scans = allSteps(wf).filter((s) =>
    /^stSoftwareAU\/NEAT-AI-core\/\.github\/actions\/gitleaks@[0-9a-f]{40}$/
      .test(String(s.uses))
  );
  assertEquals(scans.length, 1, "expected one step that runs core's scan, pinned to a commit SHA");
  assertEquals(scans[0].with, {
    checkout: "false",
    base: "origin/${{ steps.pr.outputs.base_ref || github.base_ref }}",
  });
});

/** Steps whose `run:` script spans more than one line. */
function multiLineRunSteps(wf: Workflow): Array<Record<string, unknown>> {
  return allSteps(wf).filter((s) =>
    typeof s.run === "string" && String(s.run).trim().includes("\n")
  );
}

/** First non-blank line of a `run:` script. */
function firstLine(run: string): string {
  return run.split("\n").map((l) => l.trim()).find((l) => l.length > 0) ?? "";
}

Deno.test("gitleaks workflow — every multi-line run: block enables strict mode", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const steps = multiLineRunSteps(wf);
  assert(steps.length > 0, "expected at least one multi-line run: block");
  for (const step of steps) {
    assert(
      firstLine(String(step.run)) === "set -euo pipefail",
      `run: in step "${step.name}" must start with 'set -euo pipefail' — the ` +
        `default shell is 'bash -e {0}' (errexit only). Got first line: ` +
        `"${firstLine(String(step.run))}"`,
    );
  }
});
