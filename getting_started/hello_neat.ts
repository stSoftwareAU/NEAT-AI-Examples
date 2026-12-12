/**
 * # Hello NEAT — the smallest complete NEAT-AI program
 *
 * Start here if you have never used NEAT-AI before. This file walks through
 * the five things almost every NEAT-AI program does:
 *
 * 1. **Describe the problem** as a list of examples: inputs and the answer
 *    we want for each one.
 * 2. **Create a creature**, NEAT-AI's word for a neural network. A fresh
 *    creature has random weights, so its answers are noise.
 * 3. **Evolve it.** NEAT-AI breeds a population of variations, keeps the ones
 *    that make the smallest error, and repeats. Each round is a "generation".
 *    Along the way it can add neurons and synapses (connections), so the
 *    network grows the shape the problem needs.
 * 4. **Use it.** Call `activate()` with an input to get the network's answer.
 * 5. **Save and reload it.** A creature exports to plain JSON, so you can
 *    store it and load it again later.
 *
 * The problem here is XOR ("exclusive or"): the output should be 1 when
 * exactly one of the two inputs is 1, and 0 otherwise. No straight line
 * separates the 1s from the 0s, so a single S-shaped neuron cannot solve it:
 * evolution has to grow hidden neurons, or switch a neuron to a differently
 * shaped "squash" function. That is why XOR is the classic first test.
 *
 * Run it with `./getting_started/run.sh`.
 */

import { Creature, type CreatureExport, type NeatOptions } from "@stsoftware/neat-ai";

/** One training example: what goes in, and the answer we want out. */
export interface Example {
  input: number[];
  output: number[];
}

/** Step 1: the XOR truth table, written as four training examples. */
export const XOR_EXAMPLES: readonly Example[] = [
  { input: [0, 0], output: [0] },
  { input: [0, 1], output: [1] },
  { input: [1, 0], output: [1] },
  { input: [1, 1], output: [0] },
];

/** Settings a reader may want to change while experimenting. */
export interface HelloOptions {
  /**
   * Random seed for NEAT-AI's random choices. It makes runs similar, but
   * not identical: NEAT-AI also does work in parallel, and timing varies.
   */
  seed: number;
  /** How many creatures each generation holds. More finds answers more reliably but slower. */
  populationSize: number;
  /** Stop once the mean squared error is at or below this value. */
  targetError: number;
  /** Stop after this many generations even if the target was not reached. */
  maxGenerations: number;
  /** Stop after this many minutes even if the target was not reached. */
  timeoutMinutes: number;
}

export const DEFAULT_HELLO_OPTIONS: HelloOptions = {
  seed: 42,
  populationSize: 100,
  targetError: 0.02,
  maxGenerations: 1000,
  timeoutMinutes: 2,
};

/** What a run produced, so callers (and the tests) can check it. */
export interface HelloResult {
  /** The best creature evolution found. */
  champion: Creature;
  /** Mean squared error reported by NEAT-AI for the champion. */
  error: number;
  /** How many generations ran. */
  generations: number;
  /** Neuron and synapse counts before and after evolution. */
  before: { neurons: number; synapses: number };
  after: { neurons: number; synapses: number };
}

/** Step 4: ask a creature for its answer to one input. */
export function predict(creature: Creature, input: readonly number[]): number {
  // Creatures can remember state between calls; clear it so each question
  // is answered on its own.
  creature.clearState();
  return creature.activate(Float32Array.from(input))[0];
}

/** Mean squared error of `creature` over the XOR examples (0 is perfect). */
export function meanSquaredError(creature: Creature): number {
  let total = 0;
  for (const { input, output } of XOR_EXAMPLES) {
    const difference = predict(creature, input) - output[0];
    total += difference * difference;
  }
  return total / XOR_EXAMPLES.length;
}

/** Steps 2 and 3: create a random creature and evolve it on XOR. */
export async function evolveXor(
  options: HelloOptions = DEFAULT_HELLO_OPTIONS,
): Promise<HelloResult> {
  // Step 2: two inputs, one output, random weights. No hidden neurons yet.
  const creature = new Creature(2, 1);
  const before = { neurons: creature.neurons.length, synapses: creature.synapses.length };

  // NEAT-AI trains on Float32Array records.
  const dataSet = XOR_EXAMPLES.map(({ input, output }) => ({
    input: Float32Array.from(input),
    output: Float32Array.from(output),
  }));

  const neatOptions: NeatOptions = {
    seed: options.seed,
    populationSize: options.populationSize,
    targetError: options.targetError,
    iterations: options.maxGenerations,
    timeoutMinutes: options.timeoutMinutes,
    threads: 1,
    log: 0,
    verbose: false,
    // NEAT-AI reports its progress in detail. Show only warnings and errors
    // so this program's own output is easy to read; use "info" to see it all.
    logLevel: "warn",
    // Discovery (NEAT-AI's GPU-based search for structural improvements) is
    // off here so the first run stays small; the discovery/ example shows it.
    discoverySampleRate: -1,
  };

  // Step 3: evolve. The creature we pass in is updated in place to become
  // the champion, and the result reports its error and the generation count.
  const result = await creature.evolveDataSet(dataSet, neatOptions);
  if (!Number.isFinite(result.error)) {
    throw new Error(`evolveDataSet returned a non-finite error: ${result.error}`);
  }

  return {
    champion: creature,
    error: result.error,
    generations: result.generation,
    before,
    after: { neurons: creature.neurons.length, synapses: creature.synapses.length },
  };
}

/** Step 5: save a creature as JSON text, then build a new creature from it. */
export function saveAndReload(creature: Creature): { json: string; reloaded: Creature } {
  const exported: CreatureExport = creature.exportJSON();
  const json = JSON.stringify(exported, null, 2);
  const reloaded = Creature.fromJSON(JSON.parse(json));
  return { json, reloaded };
}

async function main(): Promise<void> {
  console.log("🧠 Hello NEAT: evolving a network that learns XOR\n");

  const result = await evolveXor();

  console.log(`Generations run:  ${result.generations}`);
  console.log(`Final error:      ${result.error.toFixed(4)} (0 is perfect)`);
  console.log(
    `Network size:     ${result.before.neurons} neurons / ${result.before.synapses} synapses` +
      ` at the start → ${result.after.neurons} neurons / ${result.after.synapses} synapses now`,
  );

  console.log("\nWhat the champion answers:");
  let correct = 0;
  for (const { input, output } of XOR_EXAMPLES) {
    const answer = predict(result.champion, input);
    const rounded = answer >= 0.5 ? 1 : 0;
    if (rounded === output[0]) correct++;
    console.log(
      `  ${input[0]} XOR ${input[1]} = ${output[0]}   network says ${
        answer.toFixed(3)
      } → ${rounded}`,
    );
  }
  console.log(`\n${correct} of ${XOR_EXAMPLES.length} answers correct.`);

  const outputPath = ".getting-started/champion.json";
  const { json, reloaded } = saveAndReload(result.champion);
  Deno.mkdirSync(".getting-started", { recursive: true });
  Deno.writeTextFileSync(outputPath, json);
  console.log(`\nSaved the champion to ${outputPath}.`);
  console.log(
    `Reloaded copy gives the same answer for 0 XOR 1: ${predict(reloaded, [0, 1]).toFixed(3)}`,
  );

  if (correct < XOR_EXAMPLES.length) {
    console.log(
      "\nEvolution stopped before every answer was right. Try a longer run, for example" +
        " by raising maxGenerations in DEFAULT_HELLO_OPTIONS.",
    );
  }
}

if (import.meta.main) {
  await main();
}
