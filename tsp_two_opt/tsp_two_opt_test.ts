/**
 * Unit tests for tsp_two_opt/tsp_two_opt.ts — the `evolveRL` episode
 * adapter's reward contract, plus the CLI parsers (the `--instance`
 * extension to cover `pcb442` and the `--time-seconds=<N>` smoke-mode
 * budget flag).
 */
import { assert, assertAlmostEquals, assertEquals, assertThrows } from "@std/assert";
import { Creature } from "@stsoftware/neat-ai";
import {
  DEFAULT_MULTI_RUN_TIMEOUT_MINUTES,
  INPUT_COUNT,
  OUTPUT_COUNT,
  parseInstanceFlag,
  parseTimeSecondsFlag,
  resolveTimeoutMinutes,
  SCREENSHOT_PATH,
  screenshotPathForInstance,
  TwoOptAdapter,
} from "./tsp_two_opt.ts";
import { runEpisode } from "./environment.ts";
import { loadInstance } from "../common/tsp_instances.ts";
import { parseMultiRunFlags } from "../common/multi_run_state.ts";
import { makeCreatureExport } from "../common/creature_export_fixture.ts";

/** Deterministic controller fixtures — same topology and weights every run. */
const CONTROLLER_SEEDS = [1, 7, 42, 99] as const;

/** Build a deterministic controller with the example's real arity. */
function makeController(seed: number): Creature {
  return Creature.fromJSON(
    makeCreatureExport({ input: INPUT_COUNT, output: OUTPUT_COUNT, hidden: 6, seed }),
  );
}

/**
 * Drive one {@link TwoOptAdapter} episode the way `evolveRL()` does —
 * reset, then decode / step until the adapter terminates or the step cap
 * fires — activating the controller statelessly like the replay runner.
 */
function rollOut(adapter: TwoOptAdapter, controller: Creature, rngSeed: number) {
  const initial = adapter.reset(rngSeed);
  let observation = initial.observation;
  let state = initial.state;
  let returnValue = 0;
  let steps = 0;
  let observationWidthsOk = observation.length === INPUT_COUNT;
  while (true) {
    controller.clearState();
    const action = adapter.decodeAction(controller.activate(observation), state);
    const result = adapter.step(state, action);
    returnValue += result.reward;
    state = result.state;
    observation = result.observation;
    observationWidthsOk &&= observation.length === INPUT_COUNT;
    steps++;
    if (result.terminated || steps >= adapter.maxSteps()) break;
  }
  return { returnValue, steps, finalTour: state.tour, observationWidthsOk };
}

Deno.test(
  "TwoOptAdapter — a strict episode's evolveRL error is one minus the replay's improvement ratio",
  () => {
    const instance = loadInstance("burma14");
    const proposalBudget = 50;
    const errors: number[] = [];
    for (const seed of CONTROLLER_SEEDS) {
      const controller = makeController(seed);
      const adapter = new TwoOptAdapter(instance, proposalBudget);
      const episode = rollOut(adapter, controller, 0);
      const replay = runEpisode(controller, instance, { proposalBudget });

      assertEquals(adapter.observationLength, INPUT_COUNT);
      assert(episode.observationWidthsOk, `seed ${seed} emitted a mis-sized observation`);
      assertEquals(episode.steps, proposalBudget, `seed ${seed} episode length`);
      assertEquals(episode.finalTour, replay.finalTour, `seed ${seed} final tour`);
      // `evolveRL` maps the episode return through `max(0, -reward)`.
      const error = Math.max(0, -episode.returnValue);
      assertAlmostEquals(error, 1 - replay.improvementRatio, 1e-9, `seed ${seed} error`);
      errors.push(error);
    }
    // At least one deterministic controller genuinely shortens the tour,
    // so the error signal must be able to fall below "no progress".
    assert(errors.some((e) => e < 1), `no controller made progress: ${JSON.stringify(errors)}`);
  },
);

Deno.test(
  "TwoOptAdapter — MH episodes are reproducible for a given rngSeed and keep the error in [0, 1]",
  () => {
    const instance = loadInstance("burma14");
    const adapter = new TwoOptAdapter(instance, 100, { mode: "mh", temperature: 0.05 });
    for (const seed of CONTROLLER_SEEDS) {
      const controller = makeController(seed);
      const first = rollOut(adapter, controller, 123);
      const second = rollOut(adapter, controller, 123);
      assertEquals(second.returnValue, first.returnValue, `seed ${seed} return differs`);
      assertEquals(second.finalTour, first.finalTour, `seed ${seed} final tour differs`);
      const error = Math.max(0, -first.returnValue);
      assert(error >= 0 && error <= 1, `seed ${seed} error ${error} outside [0, 1]`);
    }
  },
);

Deno.test("parseInstanceFlag — accepts pcb442", () => {
  assertEquals(parseInstanceFlag(["--instance=pcb442"]), "pcb442");
});

Deno.test("parseInstanceFlag — accepts burma14 (regression guard)", () => {
  assertEquals(parseInstanceFlag(["--instance=burma14"]), "burma14");
});

Deno.test("parseInstanceFlag — accepts ulysses22 (regression guard)", () => {
  assertEquals(parseInstanceFlag(["--instance=ulysses22"]), "ulysses22");
});

Deno.test("parseInstanceFlag — defaults to burma14 when flag is absent", () => {
  assertEquals(parseInstanceFlag([]), "burma14");
});

Deno.test("parseInstanceFlag — unknown instance throws and mentions pcb442", () => {
  const err = assertThrows(
    () => parseInstanceFlag(["--instance=unknown"]),
    Error,
  );
  // The error message must list pcb442 as a valid option.
  if (!err.message.includes("pcb442")) {
    throw new Error(
      `Expected error message to mention pcb442, got: ${err.message}`,
    );
  }
});

Deno.test("parseTimeSecondsFlag — returns undefined when flag absent", () => {
  assertEquals(parseTimeSecondsFlag([]), undefined);
});

Deno.test("parseTimeSecondsFlag — parses --time-seconds=60", () => {
  assertEquals(parseTimeSecondsFlag(["--time-seconds=60"]), 60);
});

Deno.test("parseTimeSecondsFlag — rejects non-positive values", () => {
  assertThrows(() => parseTimeSecondsFlag(["--time-seconds=0"]), Error);
  assertThrows(() => parseTimeSecondsFlag(["--time-seconds=-5"]), Error);
});

Deno.test("parseTimeSecondsFlag — rejects non-numeric values", () => {
  assertThrows(() => parseTimeSecondsFlag(["--time-seconds=abc"]), Error);
});

Deno.test(
  "resolveTimeoutMinutes — --time-seconds=60 yields timeoutMinutes=1.0",
  () => {
    const flags = parseMultiRunFlags(["--time-seconds=60"]);
    const minutes = resolveTimeoutMinutes(
      ["--time-seconds=60"],
      flags.timeoutMinutes,
    );
    assertAlmostEquals(minutes, 1.0, 1e-9);
  },
);

Deno.test(
  "resolveTimeoutMinutes — --time-seconds=30 yields timeoutMinutes=0.5",
  () => {
    const flags = parseMultiRunFlags(["--time-seconds=30"]);
    const minutes = resolveTimeoutMinutes(
      ["--time-seconds=30"],
      flags.timeoutMinutes,
    );
    assertAlmostEquals(minutes, 0.5, 1e-9);
  },
);

Deno.test(
  "resolveTimeoutMinutes — --time-seconds beats --timeout (smoke wins)",
  () => {
    const argv = ["--time-seconds=30", "--timeout=5"];
    const flags = parseMultiRunFlags(argv);
    // Sanity check: parseMultiRunFlags still picks up --timeout=5.
    assertEquals(flags.timeoutMinutes, 5);
    const minutes = resolveTimeoutMinutes(argv, flags.timeoutMinutes);
    // Smoke (30s == 0.5 min) overrides the human-run --timeout=5.
    assertAlmostEquals(minutes, 0.5, 1e-9);
  },
);

Deno.test(
  "resolveTimeoutMinutes — falls back to --timeout=<minutes> when --time-seconds absent",
  () => {
    const argv = ["--timeout=7"];
    const flags = parseMultiRunFlags(argv);
    const minutes = resolveTimeoutMinutes(argv, flags.timeoutMinutes);
    assertEquals(minutes, 7);
  },
);

Deno.test(
  "resolveTimeoutMinutes — uses DEFAULT_MULTI_RUN_TIMEOUT_MINUTES when neither flag supplied",
  () => {
    const flags = parseMultiRunFlags([]);
    const minutes = resolveTimeoutMinutes([], flags.timeoutMinutes);
    assertEquals(minutes, DEFAULT_MULTI_RUN_TIMEOUT_MINUTES);
  },
);

Deno.test(
  "screenshotPathForInstance — burma14 stays on the canonical path",
  () => {
    assertEquals(
      screenshotPathForInstance("burma14"),
      "docs/screenshots/tsp_two_opt.svg",
    );
    // The canonical exported constant is the burma14 path for backward
    // compatibility with existing tooling.
    assertEquals(SCREENSHOT_PATH, "docs/screenshots/tsp_two_opt.svg");
  },
);

Deno.test(
  "screenshotPathForInstance — ulysses22 stays on the canonical path",
  () => {
    assertEquals(
      screenshotPathForInstance("ulysses22"),
      "docs/screenshots/tsp_two_opt.svg",
    );
  },
);

Deno.test(
  "screenshotPathForInstance — pcb442 writes to its own per-instance file",
  () => {
    // The pcb442 smoke must NEVER overwrite the canonical burma14 SVG;
    // it gets its own file so quality.sh can run the smoke without
    // touching docs/screenshots/tsp_two_opt.svg (issue #483).
    assertEquals(
      screenshotPathForInstance("pcb442"),
      "docs/screenshots/tsp_two_opt_pcb442.svg",
    );
  },
);
