/**
 * Checks for the Ockham pruning example: reading Ockham's journal, finding
 * the programs it needs, and stopping loudly when Ockham fails. The full
 * evolve-then-prune run is exercised by ./ockham_pruning/run.sh in
 * quality.sh, because it needs the Rust programs installed.
 */
import { assertEquals, assertRejects, assertStringIncludes, assertThrows } from "@std/assert";

import { Creature } from "@stsoftware/neat-ai";

import {
  networkSize,
  requiredBinary,
  runOckham,
  summariseOckhamJournal,
} from "./ockham_pruning.ts";

const JOURNAL = [
  '{"record":"start","seed":1,"hidden":6,"synapses":30,"opening_score":0.9778}',
  '{"record":"full","accepted":true,"score":0.98,"cuts":1}',
  '{"record":"stop","reason":"scan-complete","accepts":6,"final_score":0.9844,"final_hidden":6,"final_synapses":24}',
  "",
].join("\n");

Deno.test("Ockham journal summary reports the network before and after pruning", () => {
  const summary = summariseOckhamJournal(JOURNAL);
  assertEquals(summary.openingScore, 0.9778);
  assertEquals(summary.finalScore, 0.9844);
  assertEquals(summary.before, { hiddenNeurons: 6, synapses: 30 });
  assertEquals(summary.after, { hiddenNeurons: 6, synapses: 24 });
  assertEquals(summary.accepts, 6);
  assertEquals(summary.stopReason, "scan-complete");
});

Deno.test("Ockham journal summary refuses a journal from a run that did not finish", () => {
  const unfinished = JOURNAL.split("\n").filter((line) => !line.includes('"stop"')).join("\n");
  assertThrows(() => summariseOckhamJournal(unfinished), Error, "did not finish");
});

Deno.test("Ockham journal summary refuses a record with a missing number", () => {
  const broken = JOURNAL.replace('"final_synapses":24', '"final_synapses":null');
  assertThrows(() => summariseOckhamJournal(broken), Error, "final_synapses");
});

Deno.test("a missing program path names run.sh as the way to start the example", () => {
  const name = "NEAT_AI_OCKHAM_TEST_UNSET_BINARY";
  Deno.env.delete(name);
  assertThrows(() => requiredBinary(name), Error, "run.sh");
});

Deno.test("network size counts hidden neurons only", () => {
  const creature = new Creature(4, 1);
  const size = networkSize(creature);
  assertEquals(size.hiddenNeurons, 0);
  assertEquals(size.synapses, creature.synapses.length);
});

Deno.test("a failing neat_ai_ockham stops the example with its exit code", async () => {
  const tmp = await Deno.makeTempDir({ prefix: "ockham-fail-" });
  try {
    // Stand in for neat_ai_ockham with a bash script that fails. runOckham
    // passes the creature path first, so `bash <script> ...` runs the script.
    const fake = `${tmp}/fake_ockham.sh`;
    await Deno.writeTextFile(fake, "echo 'bad creature' >&2\nexit 3\n");
    const error = await assertRejects(() =>
      runOckham({
        ockham: "bash",
        scorer: "rust_scorer",
        creaturePath: fake,
        dataDir: tmp,
        outputDir: tmp,
        timeoutSeconds: 1,
      })
    );
    assertStringIncludes(String(error), "code 3");
    assertStringIncludes(String(error), "bad creature");
  } finally {
    await Deno.remove(tmp, { recursive: true });
  }
});
