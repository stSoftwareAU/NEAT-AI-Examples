/**
 * Puts hidden neurons that were designed by hand, a gene, into a creature's
 * JSON. `hybrid.ts` uses it on a run that has stalled.
 */
import type { LegacyCreatureJSON, LegacyNeuron, LegacySynapse } from "../common/legacy_types.ts";

/**
 * A hand-crafted "edit gene": a structural fragment with hidden neurons
 * and the synapses needed to wire them into a host creature. The gene
 * carries the input-side and output-side weights it expects to be
 * spliced with, so injection is reversible and self-contained.
 */
export interface InjectedGene {
  /** Hidden neurons that make up the gene (in injection order). */
  hidden: readonly LegacyNeuron[];
  /** Synapses connecting host inputs into the gene. */
  inputSynapses: readonly { fromInputIndex: number; toUUID: string; weight: number }[];
  /** Synapses connecting the gene to host outputs. */
  outputSynapses: readonly { fromUUID: string; toOutputUUID: string; weight: number }[];
  /** Synapses internal to the gene (between gene neurons). */
  internalSynapses: readonly { fromUUID: string; toUUID: string; weight: number }[];
}

/**
 * Splices the gene's hidden neurons and synapses into the host JSON.
 *
 * Host hidden and constant neurons retain their relative order before the
 * new gene neurons. Host biases and synapses survive reindexing. Gene edges
 * targeting retained constants are skipped, including compacted gene neurons.
 *
 * Returns a new {@link LegacyCreatureJSON} — the input is not mutated.
 */
export function injectGene(host: LegacyCreatureJSON, gene: InjectedGene): LegacyCreatureJSON {
  const existingUUIDs = new Set(host.neurons.map((n) => n.uuid));

  const inputs = host.neurons.filter((n) => n.type === "input");
  const outputs = host.neurons.filter((n) => n.type === "output");
  const internalHost = host.neurons.filter((n) => n.type !== "input" && n.type !== "output");
  const newGeneNeurons = gene.hidden.filter((n) => !existingUUIDs.has(n.uuid));

  const merged: LegacyNeuron[] = [
    ...inputs.map((n) => ({ ...n })),
    ...internalHost.map((n) => ({ ...n })),
    ...newGeneNeurons.map((n) => ({ ...n })),
    ...outputs.map((n) => ({ ...n })),
  ];

  // Reindex neurons to a contiguous run.
  merged.forEach((n, i) => {
    n.index = i;
  });

  const uuidToIndex = new Map<string, number>();
  for (const n of merged) uuidToIndex.set(n.uuid, n.index);

  // Translate host synapses through the new index map (uuids are stable).
  const oldIndexToUUID = new Map<number, string>();
  for (const n of host.neurons) oldIndexToUUID.set(n.index, n.uuid);

  const synapses: LegacySynapse[] = [];
  for (const s of host.synapses) {
    const fromUUID = oldIndexToUUID.get(s.from);
    const toUUID = oldIndexToUUID.get(s.to);
    if (fromUUID === undefined || toUUID === undefined) continue;
    const fromIdx = uuidToIndex.get(fromUUID);
    const toIdx = uuidToIndex.get(toUUID);
    if (fromIdx === undefined || toIdx === undefined) continue;
    synapses.push({
      from: fromIdx,
      to: toIdx,
      weight: s.weight,
      ...(s.type ? { type: s.type } : {}),
    });
  }

  // Add gene synapses, deduplicating against any host edges already present.
  const seen = new Set(synapses.map((s) => `${s.from}->${s.to}`));
  const addEdge = (from: number, to: number, weight: number) => {
    // Compaction can retain a gene UUID on a constant, which cannot accept inward edges.
    if (merged[to].type === "constant") return;
    const key = `${from}->${to}`;
    if (seen.has(key)) return;
    seen.add(key);
    synapses.push({ from, to, weight });
  };

  for (const s of gene.inputSynapses) {
    const toIdx = uuidToIndex.get(s.toUUID);
    if (toIdx === undefined) continue;
    addEdge(s.fromInputIndex, toIdx, s.weight);
  }
  for (const s of gene.internalSynapses) {
    const fromIdx = uuidToIndex.get(s.fromUUID);
    const toIdx = uuidToIndex.get(s.toUUID);
    if (fromIdx === undefined || toIdx === undefined) continue;
    addEdge(fromIdx, toIdx, s.weight);
  }
  for (const s of gene.outputSynapses) {
    const fromIdx = uuidToIndex.get(s.fromUUID);
    const toIdx = uuidToIndex.get(s.toOutputUUID);
    if (fromIdx === undefined || toIdx === undefined) continue;
    addEdge(fromIdx, toIdx, s.weight);
  }

  return {
    neurons: merged,
    synapses,
    input: host.input,
    output: host.output,
  };
}
