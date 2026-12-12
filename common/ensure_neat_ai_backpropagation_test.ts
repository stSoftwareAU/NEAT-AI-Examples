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

Deno.test("every example runner passes NEAT_AI_BACKPROP_LIB_PATH through to Deno", () => {
  const preamble = Deno.readTextFileSync(join(REPO_ROOT, "common/example_runner_preamble.sh"));
  assertStringIncludes(preamble, "ensure_neat_ai_backpropagation");
  const envVars = preamble.match(/NEAT_AI_ENV_VARS="([^"]*)"/)?.[1] ?? "";
  assert(
    envVars.split(",").includes("NEAT_AI_BACKPROP_LIB_PATH"),
    "NEAT_AI_ENV_VARS must allow NEAT_AI_BACKPROP_LIB_PATH, or NEAT-AI cannot read it",
  );
});
