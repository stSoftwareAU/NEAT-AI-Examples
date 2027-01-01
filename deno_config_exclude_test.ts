import { assert } from "@std/assert";

/**
 * The CI unit tests write their coverage into the workspace, and Cargo its
 * builds. Without a root-level `exclude`, `deno test`, `deno lint` and
 * `deno check` would take what is in there for source.
 *
 * This is a "what" test — the config is the deliverable, so it parses it and
 * asserts on structure rather than grepping text.
 */

Deno.test("deno.json excludes the directories that hold generated files", () => {
  const exclude: string[] = JSON.parse(Deno.readTextFileSync("deno.json")).exclude ?? [];
  for (const directory of [".coverage", "target"]) {
    assert(exclude.includes(directory), `deno.json "exclude" must list "${directory}"`);
  }
});
