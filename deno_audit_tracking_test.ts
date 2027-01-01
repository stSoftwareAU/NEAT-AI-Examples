import { assert, assertEquals } from "@std/assert";
import { parse } from "@std/yaml";

/**
 * Verify the audit workflow keeps tracking issues for known advisories, and
 * that only the job that does so can write issues (Issue #954).
 */

// deno-lint-ignore no-explicit-any
type Job = any;

const workflow = parse(
  Deno.readTextFileSync(".github/workflows/deno-audit.yml"),
) as { permissions: Record<string, string>; jobs: Record<string, Job> };

Deno.test("deno-audit.yml tracks the advisories of the committed lockfile", () => {
  const runs = (workflow.jobs.track.steps as Job[]).map((s) => String(s.run ?? ""));
  const track = runs.filter((run) => run.includes("advisory-track"));
  assertEquals(track.length, 1, "Expected one step that tracks advisories");
  assert(track[0].includes("--locks deno.lock"), "It must read the committed deno.lock");
});

Deno.test("deno-audit.yml tracks Develop only, never a pull request", () => {
  const condition = String(workflow.jobs.track.if);
  assert(condition.includes("github.event_name != 'pull_request'"));
  assert(condition.includes("github.ref_name == github.event.repository.default_branch"));
});

Deno.test("deno-audit.yml lets only the track job write, and only issues", () => {
  const writes = Object.entries({ workflow, ...workflow.jobs }).flatMap(([name, job]) =>
    Object.entries((job as Job).permissions ?? {})
      .filter(([, level]) => level === "write")
      .map(([scope]) => `${name}: ${scope}`)
  );
  assertEquals(writes, ["track: issues"]);
});

Deno.test("deno-audit.yml runs the tracker from one pinned commit", () => {
  const tracker = (workflow.jobs.track.steps as Job[]).find((s) =>
    s.with?.repository === "stSoftwareAU/VibeCoder"
  );
  assert(tracker, "Expected a checkout of the tracker");
  assert(/^[0-9a-f]{40}$/.test(String(tracker.with.ref)), "Pin it to a commit");
  assertEquals(tracker.with["persist-credentials"], false);
});
