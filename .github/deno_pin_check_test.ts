/**
 * The family Deno pin check runs in CI (NEAT-AI-core#1059).
 *
 * `scripts/check-deno-pin.sh` is a byte-for-byte copy of NEAT-AI-core's
 * canonical checker. It enforces that every `denoland/setup-deno` step in a
 * workflow or local composite action reads `.deno-version`, and that
 * `.deno-version` pins one exact 2.9.x release. Running it from `deno test`
 * puts it in the Unit tests job, so those rules stay enforced in CI by the
 * one shared checker rather than by a local copy of the rules.
 */

import { assert, assertEquals } from "@std/assert";

const CHECKER = new URL("../scripts/check-deno-pin.sh", import.meta.url);
const ROOT = new URL("..", import.meta.url);

Deno.test("scripts/check-deno-pin.sh passes on this repository (NEAT-AI-core#1059)", async () => {
  const { code, stdout, stderr } = await new Deno.Command("bash", {
    args: [CHECKER.pathname, "--root", ROOT.pathname],
  }).output();
  const decoder = new TextDecoder();
  const out = decoder.decode(stdout);
  const err = decoder.decode(stderr);
  assertEquals(code, 0, `check-deno-pin.sh failed (exit ${code}):\n${out}${err}`);
  assert(/^steps=[1-9]\d*$/m.test(out), `expected at least one setup-deno step, got:\n${out}`);
});
