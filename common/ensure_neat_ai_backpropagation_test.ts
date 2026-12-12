/**
 * Behavioural checks for `common/ensure_neat_ai_backpropagation.sh`: the
 * example runners must find NEAT-AI's Rust training library, or stop with
 * instructions rather than evolving without training.
 *
 * Each test copies the helper into a throw-away layout
 * (`<tmp>/Examples/common/helper.sh`, with any sibling clone at
 * `<tmp>/NEAT-AI-Backpropagation`) and points CARGO_HOME at a temporary
 * directory, so no real Rust toolchain or library is touched.
 */
import { assert, assertEquals, assertStringIncludes } from "@std/assert";
import { fromFileUrl, join } from "@std/path";

const REPO_ROOT = fromFileUrl(new URL("../", import.meta.url));
const decoder = new TextDecoder();

interface Layout {
  tmp: string;
  helper: string;
  cargoHome: string;
}

async function makeLayout(): Promise<Layout> {
  const tmp = await Deno.makeTempDir({ prefix: "backprop-helper-" });
  const common = join(tmp, "Examples", "common");
  await Deno.mkdir(common, { recursive: true });
  const helper = join(common, "helper.sh");
  await Deno.copyFile(join(REPO_ROOT, "common/ensure_neat_ai_backpropagation.sh"), helper);
  const cargoHome = join(tmp, "cargo");
  await Deno.mkdir(join(cargoHome, "lib"), { recursive: true });
  return { tmp, helper, cargoHome };
}

async function runHelper(
  layout: Layout,
  env: Record<string, string> = {},
): Promise<{ code: number; stdout: string; stderr: string }> {
  const result = await new Deno.Command("bash", {
    args: [
      "-euc",
      'source "$1"; ensure_neat_ai_backpropagation; printf "LIB=%s\\n" "${NEAT_AI_BACKPROP_LIB_PATH}"',
      "test",
      layout.helper,
    ],
    env: {
      PATH: Deno.env.get("PATH") ?? "",
      HOME: layout.tmp,
      CARGO_HOME: layout.cargoHome,
      ...env,
    },
    clearEnv: true,
    stdout: "piped",
    stderr: "piped",
  }).output();
  return {
    code: result.code,
    stdout: decoder.decode(result.stdout),
    stderr: decoder.decode(result.stderr),
  };
}

Deno.test("backprop helper stops with instructions when the library is nowhere", async () => {
  const layout = await makeLayout();
  try {
    const result = await runHelper(layout);
    assert(result.code !== 0, "a missing training library must stop the run");
    assertStringIncludes(result.stderr, "libneat_ai_backpropagation");
    assertStringIncludes(
      result.stderr,
      "git clone https://github.com/stSoftwareAU/NEAT-AI-Backpropagation",
    );
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});

Deno.test("backprop helper uses a library already installed in CARGO_HOME/lib", async () => {
  const layout = await makeLayout();
  try {
    const lib = join(layout.cargoHome, "lib", "libneat_ai_backpropagation.so");
    await Deno.writeTextFile(lib, "");
    const result = await runHelper(layout);
    assertEquals(result.code, 0, result.stderr);
    assertStringIncludes(result.stdout, `LIB=${lib}`);
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});

Deno.test("backprop helper builds a sibling clone, then points NEAT-AI at the result", async () => {
  const layout = await makeLayout();
  try {
    const scripts = join(layout.tmp, "NEAT-AI-Backpropagation", "scripts");
    await Deno.mkdir(scripts, { recursive: true });
    const lib = join(layout.cargoHome, "lib", "libneat_ai_backpropagation.so");
    await Deno.writeTextFile(
      join(scripts, "runlib.sh"),
      `#!/bin/bash\ntouch '${lib}'\nprintf '%s\\n' '${lib}'\n`,
    );
    await Deno.chmod(join(scripts, "runlib.sh"), 0o755);
    const result = await runHelper(layout);
    assertEquals(result.code, 0, result.stderr);
    assertStringIncludes(result.stdout, `LIB=${lib}`);
    // runlib's own stdout must not leak into the caller's stdout.
    assertEquals(result.stdout.trim(), `LIB=${lib}`);
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});

Deno.test("backprop helper stops when the sibling clone fails to build", async () => {
  const layout = await makeLayout();
  try {
    const scripts = join(layout.tmp, "NEAT-AI-Backpropagation", "scripts");
    await Deno.mkdir(scripts, { recursive: true });
    // A stale library must not hide the failed build.
    await Deno.writeTextFile(join(layout.cargoHome, "lib", "libneat_ai_backpropagation.so"), "");
    await Deno.writeTextFile(join(scripts, "runlib.sh"), "#!/bin/bash\nexit 7\n");
    await Deno.chmod(join(scripts, "runlib.sh"), 0o755);
    const result = await runHelper(layout);
    assert(result.code !== 0, "a failed build must stop the run");
    assertStringIncludes(result.stderr, "failed");
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});

Deno.test("backprop helper rejects a NEAT_AI_BACKPROP_LIB_PATH that is not a file", async () => {
  const layout = await makeLayout();
  try {
    const result = await runHelper(layout, {
      NEAT_AI_BACKPROP_LIB_PATH: join(layout.tmp, "missing.so"),
    });
    assert(result.code !== 0, "a wrong override must stop the run");
    assertStringIncludes(result.stderr, "not a file");
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});

Deno.test("backprop helper honours a NEAT_AI_BACKPROP_LIB_PATH that names a file", async () => {
  const layout = await makeLayout();
  try {
    const lib = join(layout.tmp, "custom.so");
    await Deno.writeTextFile(lib, "");
    const result = await runHelper(layout, { NEAT_AI_BACKPROP_LIB_PATH: lib });
    assertEquals(result.code, 0, result.stderr);
    assertStringIncludes(result.stdout, `LIB=${lib}`);
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});

/**
 * Lay out a throw-away copy of the shared runner scripts
 * (`<tmp>/Examples/common/*.sh`) with no sibling clones, then source the
 * runner preamble the way every `run.sh` does and start a Deno child with
 * the `--allow-env` list the preamble produced. The child prints the
 * training-library path it can see.
 */
async function runPreambleThenDeno(
  layout: Layout,
): Promise<{ code: number; stdout: string; stderr: string }> {
  const common = join(layout.tmp, "Examples", "common");
  for (
    const name of [
      "example_runner_preamble.sh",
      "ensure_neat_ai_backpropagation.sh",
      "ensure_neat_ai_discovery.sh",
      "ensure_neat_ai_native_scorer.sh",
    ]
  ) {
    await Deno.copyFile(join(REPO_ROOT, "common", name), join(common, name));
  }
  const child = join(layout.tmp, "print_lib.ts");
  await Deno.writeTextFile(
    child,
    'console.log(`CHILD_LIB=${Deno.env.get("NEAT_AI_BACKPROP_LIB_PATH") ?? ""}`);\n',
  );
  const result = await new Deno.Command("bash", {
    args: [
      "-euo",
      "pipefail",
      "-c",
      'REPO_ROOT="$1"; cd "$REPO_ROOT"; source common/example_runner_preamble.sh; ' +
      '"$2" run --no-prompt --allow-env="${NEAT_AI_ENV_VARS}" "$3"; echo EXAMPLE_RAN',
      "test",
      join(layout.tmp, "Examples"),
      Deno.execPath(),
      child,
    ],
    env: {
      PATH: Deno.env.get("PATH") ?? "",
      HOME: layout.tmp,
      CARGO_HOME: layout.cargoHome,
      DENO_DIR: Deno.env.get("DENO_DIR") ?? join(layout.tmp, "deno"),
    },
    clearEnv: true,
    stdout: "piped",
    stderr: "piped",
  }).output();
  return {
    code: result.code,
    stdout: decoder.decode(result.stdout),
    stderr: decoder.decode(result.stderr),
  };
}

Deno.test("an example started through the runner preamble can read the training library path", async () => {
  const layout = await makeLayout();
  try {
    const lib = join(layout.cargoHome, "lib", "libneat_ai_backpropagation.so");
    await Deno.writeTextFile(lib, "");
    const result = await runPreambleThenDeno(layout);
    assertEquals(result.code, 0, result.stderr);
    assertStringIncludes(result.stdout, `CHILD_LIB=${lib}`);
    assertStringIncludes(result.stdout, "EXAMPLE_RAN");
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});

Deno.test("the runner preamble stops before the example when the training library is missing", async () => {
  const layout = await makeLayout();
  try {
    const result = await runPreambleThenDeno(layout);
    assert(result.code !== 0, "a missing training library must stop the runner");
    assert(!result.stdout.includes("CHILD_LIB="), "the example must not start");
    assertStringIncludes(result.stderr, "libneat_ai_backpropagation");
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});
