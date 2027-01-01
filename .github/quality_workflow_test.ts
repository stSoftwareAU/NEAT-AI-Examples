// Tests for .github/workflows/quality.yml supply-chain hardening (Issue #552).
//
// Every third-party action in the repository must be pinned to an
// immutable 40-character commit SHA rather than a moving branch or tag
// (see the supply-chain hardening rules in AGENTS.md and GitHub's own
// guidance). A branch reference such as `@stable` is mutable: whoever
// controls the upstream repository can repoint the branch at malicious
// code, which then executes on the runner with the job's GITHUB_TOKEN
// and any secrets in scope.
//
// The blanket "every `uses:` is SHA-pinned" contract now lives in
// `workflow_pin_policy_test.ts`, which applies it to every committed
// workflow at once (Issue #744). The tests below pin the parts of
// quality.yml that are specific to this workflow.

import { assert, assertEquals } from "@std/assert";
import { loadWorkflow } from "./workflow_test_utils.ts";

const WORKFLOW = "quality.yml";

// The single `quality` job was split into three independent parallel
// jobs (Issue #582). The tests below pin that split: the three work job
// keys exist, none depends on another (so they run in parallel), and each
// carries its own timeout with headroom.
//
// A fourth job, the aggregate `quality` gate, was kept so the required
// branch-protection status context "Run quality checks" still reports
// after the split (PR #585). It is a pure gate: it `needs:` the three
// work jobs and runs no checkout/build steps, so it is excluded from the
// per-work-job invariants below.
//
// A fifth job, `coverage-upload` (Issue #747), consumes the lcov artefact
// produced by `unit-tests` and holds `CODECOV_TOKEN`. It runs no
// pull-request code, so it too is excluded from the work-job invariants.
//
// A sixth job, `changes` (Issue #888), classifies the changed paths so a
// docs-only pull request skips the rust-examples job, the only one that
// waits for it.

// The two work jobs that need Deno.
const WORK_JOBS = ["static-checks", "unit-tests"] as const;
// The third. The Rust examples need Cargo and nothing else, so the Deno set-up checks on
// WORK_JOBS do not apply to them (Issue #931).
const RUST_JOB = "rust-examples";
// The tests in Rust that take the place of these (Issue #934).
const CHECKS_JOB = "repository-checks";

// The aggregate gate job that fans in on the work jobs to report the
// required status context.
const GATE_JOB = "quality";

// The path-classification job the gated work jobs depend on (Issue #888).
const CHANGES_JOB = "changes";

Deno.test("quality workflow — three parallel work jobs that never wait on each other", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const jobs = wf.jobs as Record<string, Record<string, unknown>>;
  const keys = Object.keys(jobs).sort();
  assertEquals(
    keys,
    [
      "changes",
      "coverage-upload",
      "quality",
      "repository-checks",
      "rust-examples",
      "static-checks",
      "unit-tests",
    ],
    "quality workflow must define the static-checks, unit-tests and rust-examples work jobs, the aggregate 'quality' gate, the secret-bearing coverage-upload job and the 'changes' classifier (Issues #582, PR #585, Issue #747, Issue #888, Issue #931)",
  );
  // No work job depends on another — they run in parallel so the
  // critical path is the slowest job, not the sum of all steps. The two
  // Deno jobs are deliberately ungated (Issue #888): they are fast, many
  // tests read the Markdown docs, and `deno fmt --check` covers Markdown.
  for (const key of WORK_JOBS) {
    assertEquals(
      (jobs[key] as { needs?: unknown }).needs,
      undefined,
      `work job '${key}' must not 'needs:' anything — it runs on every pull request`,
    );
  }
  assertEquals(
    [(jobs[RUST_JOB] as { needs?: string | string[] }).needs].flat(),
    [CHANGES_JOB],
    "rust-examples must 'needs:' only the changes classifier",
  );
});

// A docs-only pull request skips the rust-examples job (Issue #888), but the
// gate must stay fail-safe: the skip needs a positive "docs only"
// verdict, and a cancelled run must not proceed.
Deno.test("quality workflow — rust-examples job is skipped only on a positive docs-only verdict", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const jobs = wf.jobs as Record<string, Record<string, unknown>>;
  const condition = String(jobs[RUST_JOB].if ?? "");
  assert(
    condition.includes("!cancelled()"),
    `rust-examples 'if:' must include '!cancelled()' (got '${condition}')`,
  );
  assert(
    condition.includes("needs.changes.outputs.changed != 'false'"),
    `rust-examples 'if:' must skip only when changed is exactly 'false' so a missing verdict still runs it (got '${condition}')`,
  );
});

Deno.test("quality workflow — aggregate 'quality' gate fans in on every work job", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const jobs = wf.jobs as Record<string, Record<string, unknown>>;
  const gate = jobs[GATE_JOB];
  assert(
    gate,
    `quality workflow must keep the aggregate '${GATE_JOB}' gate so the required "Run quality checks" status context still reports (PR #585)`,
  );
  // The gate reports under the former single-job name so existing branch
  // protection keeps gating PRs after the split.
  assertEquals(
    gate.name,
    "Run quality checks",
    "aggregate gate must keep the required status-context name 'Run quality checks'",
  );
  // It depends on every work job so it cannot pass unless they all do,
  // and on 'changes' so it can tell a docs-only skip from a failure.
  const needs = [...((gate.needs as string[] | undefined) ?? [])].sort();
  assertEquals(
    needs,
    [...WORK_JOBS, RUST_JOB, CHECKS_JOB, CHANGES_JOB].sort(),
    "aggregate gate must 'needs:' exactly the work jobs and 'changes'",
  );
  // It must always run so the required context reports even when a
  // dependency fails or is skipped (#677, Issue #888).
  assertEquals(
    gate.if,
    "${{ always() }}",
    "aggregate gate must keep 'if: ${{ always() }}'",
  );
});

Deno.test("quality workflow — each job sets its own timeout with headroom", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const jobs = wf.jobs as Record<string, { "timeout-minutes"?: number }>;
  for (const key of [...WORK_JOBS, RUST_JOB, CHECKS_JOB]) {
    const timeout = jobs[key]?.["timeout-minutes"];
    assert(
      typeof timeout === "number" && timeout >= 10,
      `job '${key}' must set a 'timeout-minutes' of at least 10 for reliability headroom (Issue #582)`,
    );
  }
});

Deno.test("quality workflow — every work job preserves the bump-aware checkout ref and frozen install", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const jobs = wf.jobs as Record<string, Record<string, unknown>>;
  // Only the work jobs run the suite; the aggregate gate is a pure
  // fan-in with no checkout/install steps and is excluded here.
  for (const key of WORK_JOBS) {
    const job = jobs[key];
    const steps = (job.steps ?? []) as Array<Record<string, unknown>>;
    const checkout = steps.find((s) =>
      (s.uses as string | undefined)?.startsWith("actions/checkout@") &&
      (s.with as { repository?: string } | undefined)?.repository === undefined
    );
    assert(checkout, `job '${key}' must check out the repository`);
    assertEquals(
      (checkout.with as { ref?: string }).ref,
      "${{ inputs.pr_head_ref || github.ref }}",
      `job '${key}' must preserve the workflow_dispatch auto-bump checkout ref`,
    );
    // The Deno install + cache + `deno install --frozen` block was
    // extracted into the local composite action ./.github/actions/
    // setup-deno-env (Issue #682). Each work job must invoke it with
    // install-deps: "true" so the frozen install (#418) still runs.
    const setup = steps.find((s) =>
      (s.uses as string | undefined) === "./.github/actions/setup-deno-env"
    );
    assert(
      setup,
      `job '${key}' must set up Deno via the shared ./.github/actions/setup-deno-env composite action (#682)`,
    );
    assertEquals(
      (setup.with as { "install-deps"?: string })["install-deps"],
      "true",
      `job '${key}' must pass install-deps: "true" so deps are cached and installed with the frozen lockfile (#418)`,
    );
  }
});

Deno.test("quality workflow — rust-examples builds the ref the run started on, without a cache", async () => {
  const wf = await loadWorkflow(WORKFLOW);
  const jobs = wf.jobs as Record<string, Record<string, unknown>>;
  const steps = (jobs[RUST_JOB].steps ?? []) as Array<Record<string, unknown>>;
  const checkout = steps.find((s) =>
    (s.uses as string | undefined)?.startsWith("actions/checkout@")
  );
  assert(checkout, "rust-examples must check out the repository");
  // A run started on the default branch must not build another branch's code:
  // that code could fill a cache the default branch reads (Issue #921).
  assertEquals(
    (checkout.with as { ref?: string }).ref,
    undefined,
    "rust-examples must check out the ref the run started on",
  );
  assert(
    !steps.some((s) => /^(actions\/cache|Swatinem\/rust-cache)@/.test((s.uses as string) ?? "")),
    "rust-examples must have no cache",
  );
});
