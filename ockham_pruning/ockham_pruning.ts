/**
 * Ockham Pruning — evolve a network, then let NEAT-AI-Ockham trim it.
 *
 * Evolution is good at finding a network that works, but it often leaves
 * behind synapses (and sometimes whole neurons) that no longer help. The
 * NEAT-AI family includes a separate Rust tool for that clean-up:
 * NEAT-AI-Ockham (`neat_ai_ockham`), named after Ockham's razor, the idea
 * that the simplest explanation that fits is usually best.
 *
 * This example runs the whole round trip:
 *
 *   1. Write the 4-bit even-parity truth table (16 records) as a `.bin`
 *      training file — the format every NEAT-AI tool reads.
 *   2. Evolve `new Creature(4, 1)` on it with NEAT-AI.
 *   3. Save the champion as JSON.
 *   4. Run `neat_ai_ockham` on that JSON and the same training data. Ockham
 *      tries removing synapses and neurons, scores every candidate with the
 *      native `rust_scorer`, and keeps a removal only when the score on the
 *      whole training set goes **up**. It never edits the input file.
 *   5. Read Ockham's journal (`experiments.jsonl`) and its result
 *      (`best.json`), and compare the network before and after.
 *
 * Ockham is a separate program, not part of the NEAT-AI library, so this
 * example starts it with `Deno.Command`. The run.sh wrapper finds (or
 * builds) both `neat_ai_ockham` and `rust_scorer` and passes their paths in
 * NEAT_AI_OCKHAM_BINARY_PATH and NEAT_AI_RUST_SCORER_BINARY_PATH.
 *
 * Run: ./ockham_pruning/run.sh
 */
import { join } from "@std/path";

import { Creature, type CreatureExport, type NeatOptions } from "@stsoftware/neat-ai";

import {
  classifierAccuracy,
  type DataPoint,
  generateClassificationDataset,
  INPUT_COUNT,
  OUTPUT_COUNT,
  TASK_NAME,
  TRUTH_TABLE_SIZE,
  writeBinaryClassificationDataset,
} from "../adaptive_mutation/classification_task.ts";

/** Settings for one run of the example. */
export interface OckhamPruningOptions {
  /** Seed for evolution and for the order of the training records. */
  seed: number;
  /** Creatures per generation. */
  populationSize: number;
  /** Stop evolving once the mean squared error is this small. */
  targetError: number;
  /** Stop evolving after this many generations at most. */
  maxGenerations: number;
  /** Stop evolving after this many minutes at most. */
  timeoutMinutes: number;
  /** Time budget, in seconds, that Ockham may spend pruning. */
  ockhamTimeoutSeconds: number;
  /** Folder for the data, the champion and Ockham's output. */
  workDir: string;
}

export const DEFAULT_OCKHAM_PRUNING_OPTIONS: OckhamPruningOptions = {
  seed: 7,
  populationSize: 100,
  targetError: 0.03,
  maxGenerations: 500,
  timeoutMinutes: 3,
  ockhamTimeoutSeconds: 60,
  workDir: ".ockham-pruning",
};

/** The size of a network: hidden neurons and synapses. */
export interface NetworkSize {
  hiddenNeurons: number;
  synapses: number;
}

/** What Ockham's journal says about one pruning run. */
export interface OckhamJournalSummary {
  /** Score of the creature Ockham was given (higher is better). */
  openingScore: number;
  /** Score of the creature Ockham wrote to best.json. */
  finalScore: number;
  /** Network size before pruning. */
  before: NetworkSize;
  /** Network size after pruning. */
  after: NetworkSize;
  /** How many removals Ockham kept. */
  accepts: number;
  /** Why Ockham stopped, for example "scan-complete" or a time-out. */
  stopReason: string;
}

/** Everything one run of the example produced. */
export interface OckhamPruningResult {
  /** Mean squared error NEAT-AI reported for the evolved champion. */
  evolvedError: number;
  /** What Ockham's journal reported. */
  journal: OckhamJournalSummary;
  /** Share of the 16 parity cases each network gets right (0 to 1). */
  accuracyBefore: number;
  accuracyAfter: number;
  /** Paths of the files written, for the reader to open. */
  championPath: string;
  prunedPath: string;
  journalPath: string;
}

/** Hidden neurons are every neuron that is not an input or an output. */
export function networkSize(creature: Creature): NetworkSize {
  const hidden = creature.neurons.filter((n) => n.type === "hidden").length;
  return { hiddenNeurons: hidden, synapses: creature.synapses.length };
}

function requireNumber(record: Record<string, unknown>, field: string): number {
  const value = record[field];
  if (typeof value !== "number" || !Number.isFinite(value)) {
    throw new Error(`Ockham journal "${record.record}" record has no numeric ${field}`);
  }
  return value;
}

/**
 * Read the `start` and `stop` records from Ockham's `experiments.jsonl`
 * journal. Throws if either is missing, because then Ockham did not finish.
 */
export function summariseOckhamJournal(text: string): OckhamJournalSummary {
  let start: Record<string, unknown> | undefined;
  let stop: Record<string, unknown> | undefined;
  for (const line of text.split("\n")) {
    if (line.trim() === "") continue;
    const record = JSON.parse(line) as Record<string, unknown>;
    if (record.record === "start") start = record;
    if (record.record === "stop") stop = record;
  }
  if (!start) throw new Error("Ockham journal has no start record");
  if (!stop) throw new Error("Ockham journal has no stop record; the run did not finish");
  return {
    openingScore: requireNumber(start, "opening_score"),
    finalScore: requireNumber(stop, "final_score"),
    before: {
      hiddenNeurons: requireNumber(start, "hidden"),
      synapses: requireNumber(start, "synapses"),
    },
    after: {
      hiddenNeurons: requireNumber(stop, "final_hidden"),
      synapses: requireNumber(stop, "final_synapses"),
    },
    accepts: requireNumber(stop, "accepts"),
    stopReason: String(stop.reason ?? "unknown"),
  };
}

/** Read a required environment variable that names a program, or throw. */
export function requiredBinary(name: string): string {
  const value = Deno.env.get(name);
  if (!value) {
    throw new Error(
      `${name} is not set. Start this example with ./ockham_pruning/run.sh, which finds the program.`,
    );
  }
  return value;
}

/** Step 4: run neat_ai_ockham on a saved creature. Throws if it fails. */
export async function runOckham(args: {
  ockham: string;
  scorer: string;
  creaturePath: string;
  dataDir: string;
  outputDir: string;
  timeoutSeconds: number;
}): Promise<void> {
  const output = await new Deno.Command(args.ockham, {
    args: [
      args.creaturePath,
      args.dataDir,
      "--output-dir",
      args.outputDir,
      "--timeout-seconds",
      String(args.timeoutSeconds),
      "--scorer",
      args.scorer,
    ],
    stdout: "piped",
    stderr: "piped",
  }).output();
  if (!output.success) {
    const stderr = new TextDecoder().decode(output.stderr);
    throw new Error(`neat_ai_ockham exited with code ${output.code}:\n${stderr}`);
  }
}

/** Steps 1 to 3: write the data and evolve a champion. */
export async function evolveParity(
  options: OckhamPruningOptions,
  dataDir: string,
): Promise<{ champion: Creature; error: number; dataset: DataPoint[] }> {
  // Step 1: the full truth table, so the training data covers every case.
  const dataset = generateClassificationDataset(options.seed, TRUTH_TABLE_SIZE);
  writeBinaryClassificationDataset(dataset, dataDir);

  // Step 2: four inputs, one output, random weights, no hidden neurons.
  const creature = new Creature(INPUT_COUNT, OUTPUT_COUNT);
  const neatOptions: NeatOptions = {
    seed: options.seed,
    populationSize: options.populationSize,
    targetError: options.targetError,
    iterations: options.maxGenerations,
    timeoutMinutes: options.timeoutMinutes,
    threads: 1,
    log: 0,
    verbose: false,
    logLevel: "warn",
    // GPU Discovery is off; the discovery/ example shows it.
    discoverySampleRate: -1,
  };
  const result = await creature.evolveDir(dataDir, neatOptions);
  if (!Number.isFinite(result.error)) {
    throw new Error(`evolveDir returned a non-finite error: ${result.error}`);
  }
  return { champion: creature, error: result.error, dataset };
}

/** The whole example: evolve, save, prune, compare. */
export async function runOckhamPruning(
  options: OckhamPruningOptions,
  binaries: { ockham: string; scorer: string },
): Promise<OckhamPruningResult> {
  const dataDir = join(options.workDir, "data");
  const outputDir = join(options.workDir, "ockham");
  // Start from an empty output folder so a re-run never reads an old result.
  try {
    Deno.removeSync(outputDir, { recursive: true });
  } catch (error) {
    if (!(error instanceof Deno.errors.NotFound)) throw error;
  }
  Deno.mkdirSync(outputDir, { recursive: true });

  const { champion, error, dataset } = await evolveParity(options, dataDir);

  // Step 3: save the champion. Ockham reads this file and never changes it.
  const championPath = join(options.workDir, "champion.json");
  const exported: CreatureExport = champion.exportJSON();
  Deno.writeTextFileSync(championPath, JSON.stringify(exported, null, 2));

  // Step 4: prune.
  await runOckham({
    ockham: binaries.ockham,
    scorer: binaries.scorer,
    creaturePath: championPath,
    dataDir,
    outputDir,
    timeoutSeconds: options.ockhamTimeoutSeconds,
  });

  // Step 5: read what Ockham did.
  const journalPath = join(outputDir, "experiments.jsonl");
  const prunedPath = join(outputDir, "best.json");
  const journal = summariseOckhamJournal(Deno.readTextFileSync(journalPath));
  const pruned = Creature.fromJSON(JSON.parse(Deno.readTextFileSync(prunedPath)));

  return {
    evolvedError: error,
    journal,
    accuracyBefore: classifierAccuracy(champion, dataset),
    accuracyAfter: classifierAccuracy(pruned, dataset),
    championPath,
    prunedPath,
    journalPath,
  };
}

function describeSize(size: NetworkSize): string {
  return `${size.hiddenNeurons} hidden neurons, ${size.synapses} synapses`;
}

async function main(): Promise<void> {
  console.log(`✂️  Ockham Pruning: evolve a ${TASK_NAME} network, then trim it\n`);

  const options = DEFAULT_OCKHAM_PRUNING_OPTIONS;
  const result = await runOckhamPruning(options, {
    ockham: requiredBinary("NEAT_AI_OCKHAM_BINARY_PATH"),
    scorer: requiredBinary("NEAT_AI_RUST_SCORER_BINARY_PATH"),
  });
  const { journal } = result;
  const cases = TRUTH_TABLE_SIZE;

  console.log(`Evolved champion: error ${result.evolvedError.toFixed(4)}`);
  console.log(`  before Ockham: ${describeSize(journal.before)}`);
  console.log(`  after Ockham:  ${describeSize(journal.after)}`);
  console.log(
    `  score (higher is better): ${journal.openingScore.toFixed(4)} → ${
      journal.finalScore.toFixed(4)
    }`,
  );
  console.log(
    `  parity cases right: ${Math.round(result.accuracyBefore * cases)} of ${cases} → ${
      Math.round(result.accuracyAfter * cases)
    } of ${cases}`,
  );
  console.log(`  removals kept: ${journal.accepts}; stopped because: ${journal.stopReason}`);
  console.log(`\nChampion:        ${result.championPath}`);
  console.log(`Pruned creature: ${result.prunedPath}`);
  console.log(`Ockham journal:  ${result.journalPath}`);

  if (journal.accepts === 0) {
    console.log(
      "\nOckham found nothing it could remove without lowering the score." +
        " That happens when evolution already produced a lean network.",
    );
  }
}

if (import.meta.main) {
  await main();
}
