/**
 * Behavioural checks for `common/ensure_neat_ai_ockham.sh`: the Ockham
 * example must find the neat_ai_ockham program, or stop with instructions.
 *
 * Each test copies the helper into a throw-away layout
 * (`<tmp>/Examples/common/helper.sh`, with any sibling clone at
 * `<tmp>/NEAT-AI-Ockham`) and points CARGO_HOME at a temporary directory,
 * so no real Rust toolchain or program is touched.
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
  const tmp = await Deno.makeTempDir({ prefix: "ockham-helper-" });
  const common = join(tmp, "Examples", "common");
  await Deno.mkdir(common, { recursive: true });
  const helper = join(common, "helper.sh");
  await Deno.copyFile(join(REPO_ROOT, "common/ensure_neat_ai_ockham.sh"), helper);
  const cargoHome = join(tmp, "cargo");
  await Deno.mkdir(join(cargoHome, "bin"), { recursive: true });
  return { tmp, helper, cargoHome };
}

async function writeExecutable(path: string, body: string): Promise<void> {
  await Deno.writeTextFile(path, body);
  await Deno.chmod(path, 0o755);
}

async function runHelper(
  layout: Layout,
  env: Record<string, string> = {},
): Promise<{ code: number; stdout: string; stderr: string }> {
  const result = await new Deno.Command("bash", {
    args: [
      "-euc",
      'source "$1"; ensure_neat_ai_ockham; printf "BIN=%s\\n" "${NEAT_AI_OCKHAM_BINARY_PATH}"',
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

Deno.test("Ockham helper stops with instructions when neat_ai_ockham is nowhere", async () => {
  const layout = await makeLayout();
  try {
    const result = await runHelper(layout);
    assert(result.code !== 0, "a missing neat_ai_ockham must stop the run");
    assertStringIncludes(result.stderr, "git clone https://github.com/stSoftwareAU/NEAT-AI-Ockham");
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});

Deno.test("Ockham helper uses a neat_ai_ockham already installed in CARGO_HOME/bin", async () => {
  const layout = await makeLayout();
  try {
    const bin = join(layout.cargoHome, "bin", "neat_ai_ockham");
    await writeExecutable(bin, "#!/bin/bash\n");
    const result = await runHelper(layout);
    assertEquals(result.code, 0, result.stderr);
    assertEquals(result.stdout.trim(), `BIN=${bin}`);
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});

Deno.test("Ockham helper builds a sibling clone and keeps its output off stdout", async () => {
  const layout = await makeLayout();
  try {
    const scripts = join(layout.tmp, "NEAT-AI-Ockham", "scripts");
    await Deno.mkdir(scripts, { recursive: true });
    const bin = join(layout.cargoHome, "bin", "neat_ai_ockham");
    await writeExecutable(
      join(scripts, "runlib.sh"),
      `#!/bin/bash\nprintf '#!/bin/bash\\n' > '${bin}'\nchmod +x '${bin}'\nprintf '%s\\n' '${bin}'\n`,
    );
    const result = await runHelper(layout);
    assertEquals(result.code, 0, result.stderr);
    assertEquals(result.stdout.trim(), `BIN=${bin}`);
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});

Deno.test("Ockham helper stops when the sibling clone fails to build", async () => {
  const layout = await makeLayout();
  try {
    const scripts = join(layout.tmp, "NEAT-AI-Ockham", "scripts");
    await Deno.mkdir(scripts, { recursive: true });
    // A stale install must not hide the failed build.
    await writeExecutable(join(layout.cargoHome, "bin", "neat_ai_ockham"), "#!/bin/bash\n");
    await writeExecutable(join(scripts, "runlib.sh"), "#!/bin/bash\nexit 7\n");
    const result = await runHelper(layout);
    assert(result.code !== 0, "a failed build must stop the run");
    assertStringIncludes(result.stderr, "failed");
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});

Deno.test("Ockham helper rejects a NEAT_AI_OCKHAM_BINARY_PATH that is not executable", async () => {
  const layout = await makeLayout();
  try {
    const result = await runHelper(layout, {
      NEAT_AI_OCKHAM_BINARY_PATH: join(layout.tmp, "missing"),
    });
    assert(result.code !== 0, "a wrong override must stop the run");
    assertStringIncludes(result.stderr, "not an executable");
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});
