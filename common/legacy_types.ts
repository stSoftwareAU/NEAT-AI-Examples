/**
 * Local "legacy" creature JSON types matching the index-based shape
 * accepted by `Creature.fromJSON`.
 *
 * `Creature.fromJSON` accepts either `CreatureExport` (UUID/ID-based,
 * the public serialised form) or `CreatureInternal` (index-based, used
 * during runtime construction). The `CreatureInternal` interface is not
 * exported from `@stsoftware/neat-ai`, so these example files declare an
 * equivalent local type to construct creature definitions with literal
 * `from` / `to` indices and `index` / `type: "input"` neuron fields.
 *
 * The runtime accepts these objects unchanged — see the
 * `CreatureInternal | CreatureExport` parameter on `Creature.fromJSON`.
 * `legacyJSONFromCreature` projects a live `Creature` into this shape,
 * using the same neuron names as its export.
 */

import type { Creature, CreatureExport, NeuronExport, SynapseExport } from "@stsoftware/neat-ai";

/** Legacy synapse shape: index-based `from` / `to` plus weight. */
export interface LegacySynapse {
  from: number;
  to: number;
  weight: number;
  type?: "positive" | "negative" | "condition";
}

/** Legacy neuron shape: includes `index` and the broader "input" type. */
export interface LegacyNeuron {
  type: "input" | "hidden" | "output" | "constant";
  uuid: string;
  index: number;
  bias?: number;
  squash?: string;
}

/** Legacy creature JSON: index-based, accepted by `Creature.fromJSON`. */
export interface LegacyCreatureJSON {
  neurons: LegacyNeuron[];
  synapses: LegacySynapse[];
  input: number;
  output: number;
}

/**
 * Type assertion helper: `Creature.fromJSON` accepts `CreatureInternal |
 * CreatureExport`, so the legacy shape is valid at runtime even though
 * its types are not assignable to `CreatureExport`. Cast through `unknown`
 * at the boundary where the library is invoked.
 */
export function asCreatureExport(json: LegacyCreatureJSON): CreatureExport {
  return json as unknown as CreatureExport;
}

/**
 * Project a live {@link Creature} into the index-based
 * {@link LegacyCreatureJSON} shape. Neurons and synapses keep their
 * order, weights, squashes and biases. Neuron UUIDs are taken from the
 * creature's own export, because a live input or output neuron may carry
 * no `uuid` (#946); the export names those `input-N` / `output-N`.
 */
export function legacyJSONFromCreature(creature: Creature): LegacyCreatureJSON {
  // The export omits inputs, so from index `creature.input` on its neurons
  // line up one-to-one with the creature's. exportJSON throws if a hidden
  // neuron has no uuid, so the `!` below holds.
  const exported = creature.exportJSON().neurons;
  const neurons: LegacyNeuron[] = creature.neurons.map((n, i) => ({
    type: n.type as LegacyNeuron["type"],
    squash: n.squash,
    index: i,
    bias: n.bias,
    uuid: i < creature.input ? `input-${i}` : exported[i - creature.input].uuid!,
  }));
  const synapses: LegacySynapse[] = creature.synapses.map((s) => ({
    from: s.from,
    to: s.to,
    weight: s.weight,
    ...(s.type ? { type: s.type as LegacySynapse["type"] } : {}),
  }));
  return {
    neurons,
    synapses,
    input: creature.input,
    output: creature.output,
  };
}

/** Re-export library types for convenience in example files. */
export type { CreatureExport, NeuronExport, SynapseExport };
