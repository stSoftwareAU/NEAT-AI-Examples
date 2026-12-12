/**
 * tsp_two_opt — evolve a 2-opt move selector on a nearest-neighbour seed
 * tour.
 *
 * This is a "memetic" framing of NEAT-AI as a learned **local-search
 * heuristic**: every episode starts from the deterministic
 * nearest-neighbour tour for the chosen TSPLIB instance (see
 * `common/tsp_instances.ts`) and the evolved controller proposes up to
 * {@link DEFAULT_PROPOSAL_BUDGET} 2-opt swaps to improve it. Accepted
 * swaps are applied in place; the post-budget improvement-over-NN ratio
 * is the fitness signal handed to NEAT-AI.
 *
 * Paradigm `🛠 technique` — the NEAT seed itself is uniform-random via
 * `new Creature(INPUT_COUNT, OUTPUT_COUNT)`. The hand-crafted
 * nearest-neighbour starting tour is the exempt "warm" piece (cf.
 * `crispr_injection`'s gene exemption in `AGENTS.md`).
 *
 * Evolution loop runs through `Creature.evolveRL()` with a small
 * {@link TwoOptAdapter}: `reset` returns the seed tour state and its
 * observation (edge statistics via {@link encodeObservation}),
 * `decodeAction` picks a 2-opt swap via {@link decodeProposal}, and
 * `step` applies the swap. The terminal reward is shaped so the episode
 * error is `1 - improvementRatio`, where the ratio is the
 * improvement-over-NN in `[0, 1]`.
 *
 * Australian English throughout.
 */
import { format } from "@std/fmt/duration";
import { parseArgs } from "@std/cli/parse-args";
import { ensureDirSync } from "@std/fs";
import { join } from "@std/path";
import {
  Creature,
  type CreatureExport,
  EpisodeAdapter,
  safeWriteJson,
  type StepResult,
} from "@stsoftware/neat-ai";

import {
  loadInstance,
  nearestNeighbourTour,
  tourLength,
  type TspInstance,
  type TspInstanceName,
} from "../common/tsp_instances.ts";
import { createDeterministicRandom } from "../common/deterministic_random.ts";
import { setupWorkingDirs } from "../common/working_dirs.ts";
import {
  appendMultiRunRun,
  loadMultiRunState,
  parseMultiRunFlags,
  wipeMultiRunState,
} from "../common/multi_run_state.ts";
import {
  decodeProposal,
  edgeLengths,
  encodeObservation,
  INPUT_COUNT,
  longestEdgeIndices,
  OUTPUT_COUNT,
  type TwoOptProposal,
} from "./agent.ts";
import {
  applyTwoOptSwap,
  DEFAULT_PROPOSAL_BUDGET,
  runEpisode,
  shouldAcceptSwap,
  type TwoOptAcceptanceMode,
  twoOptDelta,
} from "./environment.ts";
import { renderSideBySideTours } from "./svg.ts";
// Hybrid orchestrator is loaded as a top-level static import so the
// pcb442 dispatch can await its result without tripping Deno's
// top-level-await detector (deferred dynamic-import had blocked CLI
// startup at runtime — issue #482).
import { runHybridEvolution } from "./hybrid.ts";

// Re-export the action / observation shape so downstream consumers can
// reach a single import surface.
export { INPUT_COUNT, K_LONGEST, OUTPUT_COUNT } from "./agent.ts";

/** Default options passed to {@link evolveTwoOptController}. */
export interface EvolveOptions {
  /** Instance to evolve against. */
  instance: TspInstance;
  /** Random seed passed to NEAT-AI. */
  seed: number;
  /** Population size. */
  populationSize: number;
  /** Target error (NEAT-AI standard stop condition; `0` = perfect). */
  targetError: number;
  /** Wall-clock budget in minutes (NEAT-AI standard backstop). */
  timeoutMinutes: number;
  /** Optional generation cap for fast unit tests. */
  iterations?: number;
  /** Number of 2-opt swap proposals per episode. */
  proposalBudget: number;
  /** Pre-seeded champion to resume from (multi-run flow). */
  seedCreatureExport?: CreatureExport;
  /**
   * 2-opt swap acceptance rule used inside the episode (issue #482).
   * Defaults to `"strict"` to preserve the original `burma14` /
   * `ulysses22` behaviour. The hybrid `pcb442` orchestrator passes
   * `"mh"` for chunks that should run with Metropolis-Hastings accepts.
   */
  acceptanceMode?: TwoOptAcceptanceMode;
  /**
   * Dimensionless MH temperature consumed by the episode adapter
   * when `acceptanceMode === "mh"`. See
   * {@link import("./environment.ts").RunEpisodeOptions.temperature}
   * for the scaling rule.
   */
  temperature?: number;
}

/** Result of the evolutionary search. */
export interface EvolveResult {
  champion: Creature;
  /** Library-reported error from `evolveRL`. */
  error: number;
  /** Library-reported score from `evolveRL`. */
  score: number;
  /** Number of generations actually run. */
  generations: number;
  /** Wall-clock duration of the evolution loop in milliseconds. */
  wallclockMs: number;
}

/** Sensible defaults for direct (non-quick) runs. */
export const DEFAULT_EVOLVE_OPTIONS: Omit<EvolveOptions, "instance"> = {
  seed: 12345,
  populationSize: 40,
  // 0.05 of normalised error == champion closed at least 95% of the gap
  // between the nearest-neighbour seed and the published optimum.
  targetError: 0.05,
  timeoutMinutes: 5,
  proposalBudget: DEFAULT_PROPOSAL_BUDGET,
};

/**
 * Number of hidden neurons per layer in the seed creature. The
 * constructor accepts `layers: { count, squash }[]`; we hand-pick a
 * small two-layer stack with tanh / logistic activations so the
 * uniform-random seed has somewhere to plant features without being
 * burdened by an oversized initial topology.
 */
export const SEED_HIDDEN_LAYERS: ReadonlyArray<{ count: number; squash: string }> = [
  { count: 16, squash: "TANH" },
  { count: 12, squash: "LOGISTIC" },
];

/**
 * Build a fresh seed creature. When `seedCreatureExport` is supplied
 * (multi-run resume) the prior champion is re-hydrated via
 * {@link Creature.fromJSON} instead.
 */
export function buildSeedCreature(seedCreatureExport?: CreatureExport): Creature {
  if (seedCreatureExport !== undefined) {
    return Creature.fromJSON(seedCreatureExport);
  }
  // `layers` produces uniform-random weights for each hidden layer; the
  // overall creature is still random-noise per AGENTS.md (no hand-picked
  // weights, no hand-crafted topology beyond the stack of hidden layers
  // the issue explicitly requests via the Creature constructor).
  return new Creature(INPUT_COUNT, OUTPUT_COUNT, {
    layers: SEED_HIDDEN_LAYERS.slice(),
  });
}

/** State threaded through each {@link TwoOptAdapter} episode. */
export interface TwoOptEpisodeState {
  /** Tour under improvement (a fresh copy is made whenever a swap lands). */
  readonly tour: ReadonlyArray<number>;
  /** Current tour length, tracked incrementally from the seed length. */
  readonly length: number;
  /** Proposals still to be issued in this episode. */
  readonly proposalsLeft: number;
}

/** Acceptance-rule configuration for {@link TwoOptAdapter}. */
export interface TwoOptAdapterOptions {
  /** 2-opt acceptance rule. Default `"strict"`. */
  mode?: TwoOptAcceptanceMode;
  /**
   * Dimensionless MH temperature (only used when `mode === "mh"`).
   * Default `0`. MH accept tests draw from a PRNG seeded by the `rngSeed`
   * that `evolveRL()` hands to {@link TwoOptAdapter.reset}, so rollouts
   * are reproducible.
   */
  temperature?: number;
}

/**
 * Episode adapter for `Creature.evolveRL()` that runs one 2-opt
 * improvement episode against the supplied instance: `reset` returns the
 * nearest-neighbour seed tour, `decodeAction` picks a 2-opt swap from the
 * current tour's longest edges via {@link decodeProposal}, and `step`
 * applies it under the configured acceptance rule.
 *
 * Reward shaping maps straight onto NEAT-AI's `defaultRewardToError`
 * (`error = max(0, -reward)`): every step rewards `0` except the last,
 * which rewards `clamp(improvementRatio, 0, 1) - 1`. The episode error is
 * therefore `1 - improvementRatio`: `1` when the controller makes no
 * progress, falling as it shortens the nearest-neighbour seed tour.
 */
export class TwoOptAdapter extends EpisodeAdapter<TwoOptEpisodeState, TwoOptProposal> {
  /** Instance under improvement. */
  readonly instance: TspInstance;
  /** Number of 2-opt proposals per episode. */
  readonly proposalBudget: number;
  /** Acceptance rule applied to each proposal. */
  readonly acceptanceMode: TwoOptAcceptanceMode;

  private readonly seedTour: ReadonlyArray<number>;
  private readonly seedLength: number;
  /** MH denominator, pre-scaled so `temperature` is instance-independent. */
  private readonly mhScale: number;
  /** Per-episode MH RNG, reseeded by {@link reset}. */
  private random: () => number = Math.random;

  constructor(
    instance: TspInstance,
    proposalBudget: number,
    options: TwoOptAdapterOptions = {},
  ) {
    super();
    this.instance = instance;
    this.proposalBudget = proposalBudget;
    this.acceptanceMode = options.mode ?? "strict";
    this.seedTour = nearestNeighbourTour(instance.cities, 0);
    this.seedLength = tourLength(instance.cities, this.seedTour);
    const temperature = options.temperature ?? 0;
    this.mhScale = temperature > 0 ? temperature * Math.max(1e-9, this.seedLength) : 0;
  }

  override get observationLength(): number {
    return INPUT_COUNT;
  }

  override maxSteps(): number {
    return this.proposalBudget;
  }

  override reset(
    rngSeed: number,
  ): { observation: Float32Array; state: TwoOptEpisodeState } {
    this.random = createDeterministicRandom(rngSeed >>> 0);
    const state: TwoOptEpisodeState = {
      tour: this.seedTour.slice(),
      length: this.seedLength,
      proposalsLeft: this.proposalBudget,
    };
    return { observation: this.observe(state), state };
  }

  override decodeAction(
    creatureOutput: Float32Array,
    state: TwoOptEpisodeState,
  ): TwoOptProposal {
    const lengths = edgeLengths(this.instance.cities, state.tour);
    return decodeProposal(creatureOutput, longestEdgeIndices(lengths));
  }

  override step(
    state: TwoOptEpisodeState,
    action: TwoOptProposal,
  ): StepResult<Float32Array> & { state: TwoOptEpisodeState } {
    let tour = state.tour;
    let length = state.length;
    if (!action.noop) {
      const delta = twoOptDelta(this.instance.cities, tour, action.i, action.j);
      if (shouldAcceptSwap(delta, this.acceptanceMode, this.mhScale, this.random)) {
        tour = applyTwoOptSwap(tour.slice(), action.i, action.j);
        length += delta;
      }
    }
    const proposalsLeft = state.proposalsLeft - 1;
    const terminated = proposalsLeft <= 0;
    const next: TwoOptEpisodeState = { tour, length, proposalsLeft };
    // MH may accept more harm than good, so the ratio can dip below zero;
    // clamp it so the episode error stays in `[0, 1]`.
    const ratio = (this.seedLength - length) / Math.max(1e-9, this.seedLength);
    const reward = terminated ? Math.max(0, Math.min(1, ratio)) - 1 : 0;
    return {
      state: next,
      observation: this.observe(next),
      reward,
      terminated,
      truncated: false,
    };
  }

  private observe(state: TwoOptEpisodeState): Float32Array {
    return encodeObservation(
      this.instance.cities,
      state.tour,
      state.proposalsLeft,
      this.proposalBudget,
    );
  }
}

/**
 * Run `Creature.evolveRL()` against a fresh {@link TwoOptAdapter}. The
 * episode error is `1 - improvementRatio` (see the adapter's reward
 * shaping), so `targetError` is the fraction of the seed tour length the
 * champion has yet to remove.
 */
export async function evolveTwoOptController(
  options: EvolveOptions,
): Promise<EvolveResult> {
  const seedCreature = buildSeedCreature(options.seedCreatureExport);
  const adapter = new TwoOptAdapter(options.instance, options.proposalBudget, {
    mode: options.acceptanceMode,
    temperature: options.temperature,
  });

  const loopStart = Date.now();
  const result = await seedCreature.evolveRL(adapter, {
    populationSize: options.populationSize,
    iterations: options.iterations,
    timeoutMinutes: options.timeoutMinutes,
    targetError: Math.max(0, options.targetError),
    seed: options.seed >>> 0,
    // One episode per creature — the strict environment is fully
    // deterministic, and MH episodes are seeded per generation.
    episodesPerCreature: 1,
    // Deterministic inline rollouts, matching the other evolveRL examples.
    threads: 1,
  });

  const wallclockMs = Date.now() - loopStart;

  return {
    champion: seedCreature,
    error: result.error,
    score: result.score,
    generations: result.generation,
    wallclockMs,
  };
}

/** Slug used by the multi-run persistence helpers and chart artefact paths. */
export const EXAMPLE_SLUG = "tsp_two_opt";

/**
 * Path to the side-by-side SVG snapshot the runner emits for the README.
 *
 * This is the canonical burma14/ulysses22 path. The pcb442 hybrid smoke
 * writes to a separate per-instance file via
 * {@link screenshotPathForInstance} so the canonical SVG is never
 * overwritten by a 60s smoke run (issue #483).
 */
export const SCREENSHOT_PATH = "docs/screenshots/tsp_two_opt.svg";

/**
 * Resolve the side-by-side SVG path for a given TSP instance.
 *
 * `burma14` and `ulysses22` share the canonical {@link SCREENSHOT_PATH}
 * for backward compatibility with the original single-instance runner.
 * `pcb442` writes to its own per-instance file so the 60s smoke run wired
 * into `quality.sh` cannot clobber the canonical burma14 SVG.
 */
export function screenshotPathForInstance(instanceName: TspInstanceName): string {
  if (instanceName === "pcb442") {
    return "docs/screenshots/tsp_two_opt_pcb442.svg";
  }
  return SCREENSHOT_PATH;
}

/** Default `targetError` for a multi-run invocation. */
export const DEFAULT_MULTI_RUN_TARGET_ERROR = 0.05;

/** Default wall-clock budget for a single multi-run invocation. */
export const DEFAULT_MULTI_RUN_TIMEOUT_MINUTES = 5;

/** Parse the `--instance` CLI flag (defaults to `burma14`). */
export function parseInstanceFlag(argv: readonly string[]): TspInstanceName {
  const args = parseArgs(argv as string[], {
    string: ["instance"],
    default: { instance: "burma14" },
  });
  const value = String(args.instance);
  if (value !== "burma14" && value !== "ulysses22" && value !== "pcb442") {
    throw new Error(
      `Unknown --instance=${value}; valid options are burma14|ulysses22|pcb442`,
    );
  }
  return value;
}

/**
 * Parse the `--time-seconds=<N>` CLI flag. Returns `undefined` when the
 * flag is absent so callers can fall back to `--timeout=<minutes>` or the
 * documented default. A non-integer or non-positive value throws.
 *
 * The flag is the bounded "smoke mode" budget — `quality.sh` passes a
 * sub-minute value so CI can exercise the harness in seconds rather than
 * waiting on a multi-hour run.
 */
export function parseTimeSecondsFlag(argv: readonly string[]): number | undefined {
  const args = parseArgs(argv as string[], {
    string: ["time-seconds"],
  });
  const raw = args["time-seconds"];
  if (raw === undefined) return undefined;
  const value = Number(raw);
  if (!Number.isFinite(value) || value <= 0) {
    throw new Error(
      `Invalid --time-seconds=${raw}; expected a positive number of seconds`,
    );
  }
  return value;
}

/**
 * Resolve the effective wall-clock budget in minutes from the CLI flags.
 *
 * Precedence (smoke beats human run):
 * 1. `--time-seconds=<N>` — converted via `N / 60`.
 * 2. `--timeout=<minutes>` (forwarded from {@link parseMultiRunFlags}).
 * 3. Documented {@link DEFAULT_MULTI_RUN_TIMEOUT_MINUTES} default.
 */
export function resolveTimeoutMinutes(
  argv: readonly string[],
  timeoutMinutesFromFlags: number | undefined,
  defaultMinutes: number = DEFAULT_MULTI_RUN_TIMEOUT_MINUTES,
): number {
  const seconds = parseTimeSecondsFlag(argv);
  if (seconds !== undefined) return seconds / 60;
  if (timeoutMinutesFromFlags !== undefined) return timeoutMinutesFromFlags;
  return defaultMinutes;
}

if (import.meta.main) {
  const start = Date.now();

  console.log("🧭 tsp_two_opt — learned 2-opt local-search heuristic");
  console.log("");

  const { creaturesDir } = setupWorkingDirs(".synthetic-tsp-two-opt");
  const instanceName = parseInstanceFlag(Deno.args);
  const instance = loadInstance(instanceName);

  const quick = Deno.env.get("TSP_TWO_OPT_QUICK") === "1";
  let quickBaseDir: string | undefined;
  if (quick) {
    quickBaseDir = await Deno.makeTempDir({ prefix: "tsp_two_opt_quick_" });
    console.log(
      "⚡ Quick mode (TSP_TWO_OPT_QUICK=1): tiny iterations cap, ephemeral artefacts " +
        `under ${quickBaseDir}`,
    );
  }

  const flags = parseMultiRunFlags(Deno.args);
  if (flags.fresh) {
    console.log("🧹 --fresh: wiping prior multi-run state.");
    await wipeMultiRunState(EXAMPLE_SLUG, quickBaseDir);
  }

  const persisted = await loadMultiRunState(EXAMPLE_SLUG, quickBaseDir);
  const resumed = persisted.creatureExport !== undefined;

  const timeoutMinutes = resolveTimeoutMinutes(Deno.args, flags.timeoutMinutes);
  const targetError = flags.targetError ?? DEFAULT_MULTI_RUN_TARGET_ERROR;

  console.log(
    `📍 Instance: ${instance.name} (${instance.cities.length} cities, ` +
      `optimum ${instance.optimum})`,
  );
  console.log(
    `🧬 Evolving controller via Creature.evolveRL() — ` +
      `targetError=${targetError.toFixed(3)}, timeoutMinutes=${timeoutMinutes}` +
      (quick ? ", iterations=2 (quick mode)" : ""),
  );

  const evolveOptions: EvolveOptions = {
    instance,
    ...DEFAULT_EVOLVE_OPTIONS,
    timeoutMinutes,
    targetError,
    iterations: quick ? 2 : DEFAULT_EVOLVE_OPTIONS.iterations,
    seedCreatureExport: persisted.creatureExport,
  };

  // On pcb442 the runner dispatches to the hybrid orchestrator
  // (issue #482) — chained evolveRL chunks with memetic re-seed,
  // stall-triggered CRISPR splicing, and MH acceptance on chunks 2+.
  // burma14 / ulysses22 still take the single-evolveRL path with
  // strict acceptance; the hybrid orchestrator does not touch them.
  let result: EvolveResult;
  if (instanceName === "pcb442") {
    const hybrid = await runHybridEvolution({
      instance,
      totalTimeMinutes: timeoutMinutes,
      chunks: 2,
      populationSize: evolveOptions.populationSize,
      seed: evolveOptions.seed,
      iterationsPerChunk: evolveOptions.iterations,
      proposalBudget: evolveOptions.proposalBudget,
      // The 60s smoke run gets only ~30s per chunk on a 442-city
      // instance — chunk 1 from a random NEAT seed almost always
      // produces ~0 improvement and the stall detector fires.
      // `forceCrispr` removes the dependency on that probabilistic
      // behaviour so the harness reliably sees the splice marker.
      forceCrispr: true,
    });
    result = hybrid.chunks[hybrid.chunks.length - 1].result;
    // `hybrid.champion` is the final-chunk creature; ensure the
    // downstream replay / save flow uses it as the champion.
    result = {
      ...result,
      champion: hybrid.champion,
    };
  } else {
    result = await evolveTwoOptController(evolveOptions);
  }

  if (resumed) {
    console.log(`🔁 Resumed from prior champion (run ${persisted.nextRunIndex}).`);
  } else {
    console.log(`🌱 Fresh start — run ${persisted.nextRunIndex} begins from random noise.`);
  }

  // Replay the champion on the deterministic instance so we can report
  // the achieved improvement ratio and render the side-by-side SVG.
  const replay = runEpisode(result.champion, instance, {
    proposalBudget: evolveOptions.proposalBudget,
    recordFrames: false,
  });

  console.log(
    `\n✅ Champion ratio=${(replay.improvementRatio * 100).toFixed(1)}% ` +
      `(seed length ${replay.seedLength.toFixed(2)}, ` +
      `final length ${replay.finalLength.toFixed(2)}, ` +
      `optimum ${replay.optimum}, accepted ${replay.proposalsAccepted}/${replay.proposalsIssued}, ` +
      `wallclock=${(result.wallclockMs / 1000).toFixed(1)}s).`,
  );

  // Save the champion and update multi-run persistence.
  const championPath = join(creaturesDir, "champion.json");
  const championExport: CreatureExport = result.champion.exportJSON();
  await safeWriteJson(championPath, championExport);
  console.log(`💾 Saved champion to ${championPath}`);

  await appendMultiRunRun(EXAMPLE_SLUG, {
    creatureExport: championExport,
    // This example does not request evolveRL milestone statistics; we
    // record nothing here, but the champion is still persisted so
    // subsequent runs resume from this state.
    newSamples: [],
    runIndex: persisted.nextRunIndex,
    baseCumulativeGen: persisted.lastCumulativeGen,
  }, quickBaseDir);

  // Render the side-by-side SVG (seed vs improved tour).
  const svg = renderSideBySideTours({
    cities: instance.cities,
    left: {
      title: "Nearest-neighbour seed",
      tour: replay.seedTour,
      length: replay.seedLength,
    },
    right: {
      title: "Post-evolution improved",
      tour: replay.finalTour,
      length: replay.finalLength,
    },
    optimum: instance.optimum,
    instanceName: instance.name,
    proposalBudget: evolveOptions.proposalBudget,
  });
  const canonicalScreenshot = screenshotPathForInstance(instanceName);
  if (quick && quickBaseDir !== undefined) {
    const tmpScreenshots = join(quickBaseDir, "screenshots");
    ensureDirSync(tmpScreenshots);
    // Reuse the canonical basename inside the temp dir so an inspector
    // can correlate the ephemeral output with the canonical file.
    const tmpName = instanceName === "pcb442" ? "tsp_two_opt_pcb442.svg" : "tsp_two_opt.svg";
    await Deno.writeTextFile(join(tmpScreenshots, tmpName), svg);
    console.log("⏭️  Quick mode: skipped overwriting canonical screenshot");
  } else {
    ensureDirSync("docs/screenshots");
    await Deno.writeTextFile(canonicalScreenshot, svg);
    console.log(`🖼️  Wrote screenshot ${canonicalScreenshot}`);
  }

  if (quick && quickBaseDir !== undefined) {
    try {
      await Deno.remove(quickBaseDir, { recursive: true });
    } catch {
      // Best-effort cleanup.
    }
  }

  console.log(
    `\n🏁 Example completed in ${format(Date.now() - start, { ignoreZero: true })}`,
  );
}
