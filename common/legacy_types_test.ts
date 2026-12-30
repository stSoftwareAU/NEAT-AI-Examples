/**
 * Unit tests for the shared legacy creature JSON helpers (issue #946).
 *
 * These are "what" tests — they project a live creature and assert on the
 * neuron names it produces and on a round trip back through the real
 * library.
 */

import { assertEquals } from "@std/assert";
import { Creature } from "@stsoftware/neat-ai";

import { asCreatureExport, legacyJSONFromCreature } from "./legacy_types.ts";

Deno.test("legacyJSONFromCreature names inputs, hidden and output neurons as the export does", () => {
  const creature = new Creature(2, 3, { layers: [{ count: 2 }] });
  const projected = legacyJSONFromCreature(creature);
  const exported = creature.exportJSON();

  const uuidsOf = (type: string) =>
    projected.neurons.filter((n) => n.type === type).map((n) => n.uuid);

  assertEquals(uuidsOf("input"), ["input-0", "input-1"]);
  assertEquals(uuidsOf("output"), ["output-0", "output-1", "output-2"]);

  const hiddenUUIDs = exported.neurons.filter((n) => n.type === "hidden").map((n) => n.uuid);
  assertEquals(hiddenUUIDs.length, 2);
  assertEquals(uuidsOf("hidden"), hiddenUUIDs);
});

Deno.test("legacyJSONFromCreature round-trips through Creature.fromJSON to the same export", () => {
  const creature = new Creature(2, 3, { layers: [{ count: 2 }] });
  const roundTripped = Creature.fromJSON(asCreatureExport(legacyJSONFromCreature(creature)));
  const original = creature.exportJSON();
  const result = roundTripped.exportJSON();

  assertEquals(result.neurons, original.neurons);
  assertEquals(result.synapses, original.synapses);
});
