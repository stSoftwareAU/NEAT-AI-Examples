import { assert, assertAlmostEquals, assertEquals } from "@std/assert";
import { Creature } from "@stsoftware/neat-ai";
import {
  DEFAULT_HELLO_OPTIONS,
  evolveXor,
  meanSquaredError,
  predict,
  saveAndReload,
  XOR_EXAMPLES,
} from "./hello_neat.ts";

Deno.test("XOR_EXAMPLES is the four-row XOR truth table", () => {
  assertEquals(XOR_EXAMPLES.length, 4);
  for (const { input, output } of XOR_EXAMPLES) {
    assertEquals(output[0], input[0] !== input[1] ? 1 : 0);
  }
});

Deno.test("a fresh creature answers with a finite number", () => {
  const creature = new Creature(2, 1);
  for (const { input } of XOR_EXAMPLES) {
    assert(Number.isFinite(predict(creature, input)));
  }
  assert(Number.isFinite(meanSquaredError(creature)));
});

Deno.test("saveAndReload produces JSON whose creature gives the same answers", () => {
  const creature = new Creature(2, 1);
  const { json, reloaded } = saveAndReload(creature);
  assert(json.length > 0);
  for (const { input } of XOR_EXAMPLES) {
    assertAlmostEquals(predict(reloaded, input), predict(creature, input), 1e-6);
  }
});

Deno.test({
  name: "evolveXor returns a valid champion with a finite error",
  // The NEAT runtime keeps native libraries open between tests.
  sanitizeResources: false,
  sanitizeOps: false,
  fn: async () => {
    const result = await evolveXor({ ...DEFAULT_HELLO_OPTIONS, maxGenerations: 3 });
    assert(Number.isFinite(result.error));
    assert(result.generations >= 1);
    assertEquals(result.champion.input, 2);
    assertEquals(result.champion.output, 1);
    for (const { input } of XOR_EXAMPLES) {
      assert(Number.isFinite(predict(result.champion, input)));
    }
  },
});
