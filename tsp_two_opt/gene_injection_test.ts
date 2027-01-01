/**
 * Tests of gene_injection.ts. The networks are small ones, because the splicing
 * doesn't depend on the travelling salesman.
 */
import { assert, assertEquals, assertGreaterOrEqual } from "@std/assert";
import { Creature } from "@stsoftware/neat-ai";

import { type InjectedGene, injectGene } from "./gene_injection.ts";
import { asCreatureExport, legacyJSONFromCreature } from "../common/legacy_types.ts";

const INPUT_COUNT = 2;
const OUTPUT_COUNT = 1;
const GENE_NEURON_UUIDS = ["gene-hidden-0", "gene-hidden-1"] as const;

/** Two TANH neurons that compare the two inputs. */
function createGene(): InjectedGene {
  return {
    hidden: [
      {
        type: "hidden",
        squash: "TANH",
        index: 0, // Re-indexed during injection.
        bias: 0.5,
        uuid: GENE_NEURON_UUIDS[0],
      },
      {
        type: "hidden",
        squash: "TANH",
        index: 0,
        bias: -0.5,
        uuid: GENE_NEURON_UUIDS[1],
      },
    ],
    inputSynapses: [
      { fromInputIndex: 0, toUUID: GENE_NEURON_UUIDS[0], weight: 4.0 },
      { fromInputIndex: 1, toUUID: GENE_NEURON_UUIDS[0], weight: -3.5 },
      { fromInputIndex: 0, toUUID: GENE_NEURON_UUIDS[1], weight: -3.0 },
      { fromInputIndex: 1, toUUID: GENE_NEURON_UUIDS[1], weight: 3.5 },
    ],
    outputSynapses: [
      { fromUUID: GENE_NEURON_UUIDS[0], toOutputUUID: "output-0", weight: 5.0 },
      { fromUUID: GENE_NEURON_UUIDS[1], toOutputUUID: "output-0", weight: 5.0 },
    ],
    internalSynapses: [],
  };
}

Deno.test("injectGene adds the gene's hidden neurons to a host without any", () => {
  const host = legacyJSONFromCreature(new Creature(INPUT_COUNT, OUTPUT_COUNT));
  const gene = createGene();
  const merged = injectGene(host, gene);

  const hostHidden = host.neurons.filter((n) => n.type === "hidden").length;
  const mergedHidden = merged.neurons.filter((n) => n.type === "hidden").length;
  assertEquals(mergedHidden - hostHidden, gene.hidden.length);

  const uuids = new Set(merged.neurons.map((n) => n.uuid));
  for (const u of GENE_NEURON_UUIDS) {
    assert(uuids.has(u), `injected creature should contain gene UUID ${u}`);
  }

  // Indices are contiguous starting from zero.
  const indices = merged.neurons.map((n) => n.index).sort((a, b) => a - b);
  for (let i = 0; i < indices.length; i++) {
    assertEquals(indices[i], i);
  }

  // The merged creature must validate.
  const c = Creature.fromJSON(asCreatureExport(merged));
  c.validate();
});

Deno.test("injectGene preserves existing host synapses", () => {
  const host = legacyJSONFromCreature(new Creature(INPUT_COUNT, OUTPUT_COUNT));
  const merged = injectGene(host, createGene());
  // Each host synapse should be re-mapped into the merged synapse list.
  assertGreaterOrEqual(merged.synapses.length, host.synapses.length);
});

Deno.test("injectGene is idempotent — re-injecting does not duplicate the gene", () => {
  const host = legacyJSONFromCreature(new Creature(INPUT_COUNT, OUTPUT_COUNT));
  const once = injectGene(host, createGene());
  const twice = injectGene(once, createGene());
  // Same neuron count + same synapse count after the second injection.
  assertEquals(twice.neurons.length, once.neurons.length);
  assertEquals(twice.synapses.length, once.synapses.length);
});

Deno.test("injectGene does not mutate the host JSON", () => {
  const host = legacyJSONFromCreature(new Creature(INPUT_COUNT, OUTPUT_COUNT));
  const beforeNeuronCount = host.neurons.length;
  const beforeSynapseCount = host.synapses.length;
  injectGene(host, createGene());
  assertEquals(host.neurons.length, beforeNeuronCount);
  assertEquals(host.synapses.length, beforeSynapseCount);
});

/** Two constants, one supplying a hidden neuron's only inward connection. */
function createConstantChampion(): Creature {
  const champion = Creature.fromJSON(asCreatureExport({
    input: INPUT_COUNT,
    output: OUTPUT_COUNT,
    neurons: [
      { type: "input", index: 0, uuid: "input-0" },
      { type: "input", index: 1, uuid: "input-1" },
      { type: "constant", index: 2, uuid: "host-constant-0", bias: 1.25 },
      { type: "constant", index: 3, uuid: "host-constant-1", bias: -0.75 },
      { type: "hidden", index: 4, uuid: "host-hidden-0", bias: 0.125, squash: "IDENTITY" },
      { type: "hidden", index: 5, uuid: "host-hidden-1", bias: 0.25, squash: "IDENTITY" },
      { type: "output", index: 6, uuid: "output-0", bias: -0.125, squash: "IDENTITY" },
    ],
    synapses: [
      { from: 0, to: 4, weight: 0.5 },
      { from: 1, to: 4, weight: -0.25 },
      { from: 2, to: 5, weight: 2 },
      { from: 3, to: 6, weight: -3 },
      { from: 4, to: 6, weight: 0.75 },
      { from: 5, to: 6, weight: -0.5 },
    ],
  }));
  champion.validate();
  return champion;
}

const EMPTY_GENE: InjectedGene = {
  hidden: [],
  inputSynapses: [],
  internalSynapses: [],
  outputSynapses: [],
};

/** A synapse reduced to the fields the splice contract is stated in. */
interface NamedEdge {
  from: string;
  to: string;
  weight: number;
}

/** Names each exported synapse by its neuron UUIDs. */
function nameSynapses(
  synapses: readonly { fromUUID?: string; toUUID?: string; weight: number }[],
): NamedEdge[] {
  return synapses.map((s) => ({ from: s.fromUUID ?? "", to: s.toUUID ?? "", weight: s.weight }));
}

Deno.test("injectGene preserves constants, host order and connections through reindexing", () => {
  const champion = createConstantChampion();
  const before = champion.exportJSON();
  for (const interleaved of [false, true]) {
    const host = legacyJSONFromCreature(champion);
    if (interleaved) {
      // The library normalises constants first; the JSON splicer also accepts interleaving.
      const order = [0, 1, 4, 2, 5, 3, 6];
      const newIndices = new Map(order.map((oldIndex, newIndex) => [oldIndex, newIndex]));
      host.neurons = order.map((oldIndex, index) => ({ ...host.neurons[oldIndex], index }));
      host.synapses = host.synapses.map((s) => ({
        ...s,
        from: newIndices.get(s.from)!,
        to: newIndices.get(s.to)!,
      }));
    }
    Creature.fromJSON(asCreatureExport(host)).validate();
    const snapshot = structuredClone(host);
    for (const gene of [EMPTY_GENE, createGene()]) {
      const merged = injectGene(host, gene);
      const restored = Creature.fromJSON(asCreatureExport(merged));
      restored.validate();
      assertEquals(merged.input, INPUT_COUNT);
      assertEquals(merged.output, OUTPUT_COUNT);
      assertEquals(merged.neurons.map((n) => n.uuid), [
        ...host.neurons.slice(0, -OUTPUT_COUNT).map((n) => n.uuid),
        ...gene.hidden.map((n) => n.uuid),
        "output-0",
      ]);
      assertEquals(merged.neurons.map((n) => n.index), merged.neurons.map((_, i) => i));
      assertEquals(
        restored.exportJSON().neurons.filter((n) => !n.uuid?.startsWith("gene-")),
        before.neurons,
      );
      const restoredEdges = nameSynapses(restored.exportJSON().synapses);
      for (const edge of nameSynapses(before.synapses)) {
        assert(
          restoredEdges.some((s) =>
            s.from === edge.from && s.to === edge.to && s.weight === edge.weight
          ),
          `host edge must survive: ${JSON.stringify(edge)}`,
        );
      }
      for (const input of [[0, 0], [1, -1], [-0.25, 0.75]]) {
        const output = restored.activate(new Float32Array(input));
        assertEquals(output.length, OUTPUT_COUNT);
        assert(output.every(Number.isFinite));
        if (gene.hidden.length === 0) {
          assertEquals(Array.from(output), Array.from(champion.activate(new Float32Array(input))));
        }
      }
      assertEquals(host, snapshot, "injection must leave the host JSON unchanged");
      assertEquals(champion.exportJSON(), before, "injection must leave the live host unchanged");
    }
  }
});

Deno.test(
  "injectGene preserves synapse type (condition) through re-indexing — regression for IF-neuron validation",
  () => {
    // Build a minimal host that has an IF output neuron.  An IF neuron
    // requires at least one incoming synapse with type "condition"; without
    // it Creature.validate() throws "-10) 'IF' should have a condition(s)".
    // This test reproduces the failure that occurred when injectGene
    // silently dropped the `type` field during index re-mapping.
    const host = {
      input: 2,
      output: 1,
      neurons: [
        { type: "input" as const, squash: undefined, index: 0, uuid: "h-in-0" },
        { type: "input" as const, squash: undefined, index: 1, uuid: "h-in-1" },
        { type: "hidden" as const, squash: "TANH", index: 2, bias: 0.1, uuid: "h-hidden-0" },
        // IF output neuron — needs a condition synapse to pass validate().
        { type: "output" as const, squash: "IF", index: 3, bias: 0.0, uuid: "h-out-0" },
      ],
      synapses: [
        { from: 0, to: 2, weight: 0.5 },
        // Condition synapse — the IF neuron gate.
        { from: 0, to: 3, weight: 1.0, type: "condition" as const },
        // Positive branch synapse through hidden.
        { from: 2, to: 3, weight: 0.8, type: "positive" as const },
        // Negative branch synapse — IF neurons require at least one.
        { from: 1, to: 3, weight: -0.5, type: "negative" as const },
      ],
    };

    // Construct a simple one-output gene that wires into the same output neuron.
    const gene = {
      hidden: [
        { type: "hidden" as const, squash: "TANH", index: 0, bias: 0.2, uuid: "g-h-0" },
      ],
      inputSynapses: [{ fromInputIndex: 1, toUUID: "g-h-0", weight: 0.6 }],
      // Gene adds an extra (positive) edge to the IF output — condition
      // synapses still belong solely to the host and must survive intact.
      outputSynapses: [{ fromUUID: "g-h-0", toOutputUUID: "h-out-0", weight: 0.4 }],
      internalSynapses: [],
    };

    const merged = injectGene(host, gene);

    // All three typed synapses from the host must survive the re-index.
    const conditionSynapses = merged.synapses.filter((s) => s.type === "condition");
    assertEquals(
      conditionSynapses.length,
      1,
      "condition synapse must be preserved through injectGene re-indexing",
    );
    const negativeSynapses = merged.synapses.filter((s) => s.type === "negative");
    assertEquals(
      negativeSynapses.length,
      1,
      "negative synapse must be preserved through injectGene re-indexing",
    );

    // The merged creature must validate — the IF neuron must still have its
    // condition and negative synapses after the gene is applied.
    const c = Creature.fromJSON(asCreatureExport(merged));
    c.validate();
  },
);
