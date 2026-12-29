/**
 * Shared test layout for the helpers that find NEAT-AI's native Rust
 * libraries (`common/ensure_neat_ai_*.sh`).
 *
 * The helpers are copied into a throw-away layout
 * (`<tmp>/Examples/common/`, with any sibling clone at `<tmp>/<repository>`)
 * and CARGO_HOME points at a temporary directory, so no real Rust toolchain
 * or library is touched.
 */
import { fromFileUrl, join } from "@std/path";

const REPO_ROOT = fromFileUrl(new URL("../", import.meta.url));
const decoder = new TextDecoder();

/** One native library and the helper script that ensures it. */
export interface NativeLibrary {
  script: string;
  functionName: string;
  envVar: string;
  stem: string;
  repository: string;
}

export const BACKPROPAGATION_LIBRARY: NativeLibrary = {
  script: "ensure_neat_ai_backpropagation.sh",
  functionName: "ensure_neat_ai_backpropagation",
  envVar: "NEAT_AI_BACKPROP_LIB_PATH",
  stem: "neat_ai_backpropagation",
  repository: "NEAT-AI-Backpropagation",
};

export const NEAT_AI_LIBRARY: NativeLibrary = {
  script: "ensure_neat_ai_library.sh",
  functionName: "ensure_neat_ai_library",
  envVar: "NEAT_AI_LIB_PATH",
  stem: "neat_ai",
  repository: "NEAT-AI",
};

export interface Layout {
  library: NativeLibrary;
  tmp: string;
  helper: string;
  cargoHome: string;
}

export interface RunResult {
  code: number;
  stdout: string;
  stderr: string;
}

async function copyCommon(tmp: string, name: string): Promise<void> {
  await Deno.copyFile(join(REPO_ROOT, "common", name), join(tmp, "Examples", "common", name));
}

export async function makeLayout(library: NativeLibrary): Promise<Layout> {
  const tmp = await Deno.makeTempDir({ prefix: "native-library-helper-" });
  const common = join(tmp, "Examples", "common");
  await Deno.mkdir(common, { recursive: true });
  await copyCommon(tmp, "ensure_native_library.sh");
  await copyCommon(tmp, library.script);
  const cargoHome = join(tmp, "cargo");
  await Deno.mkdir(join(cargoHome, "lib"), { recursive: true });
  return { library, tmp, helper: join(common, library.script), cargoHome };
}

/** Put an empty stand-in library in CARGO_HOME/lib and return its path. */
export async function installFakeLibrary(
  layout: Layout,
  library: NativeLibrary = layout.library,
): Promise<string> {
  const lib = join(layout.cargoHome, "lib", `lib${library.stem}.so`);
  await Deno.writeTextFile(lib, "");
  return lib;
}

async function runBash(args: string[], env: Record<string, string>): Promise<RunResult> {
  const result = await new Deno.Command("bash", {
    args,
    env,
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

function baseEnv(layout: Layout): Record<string, string> {
  return {
    PATH: Deno.env.get("PATH") ?? "",
    HOME: layout.tmp,
    CARGO_HOME: layout.cargoHome,
  };
}

/** Source the helper, call its function and print the exported path. */
export function runHelper(
  layout: Layout,
  env: Record<string, string> = {},
): Promise<RunResult> {
  const { functionName, envVar } = layout.library;
  return runBash([
    "-euc",
    `source "$1"; ${functionName}; printf "LIB=%s\\n" "\${${envVar}}"`,
    "test",
    layout.helper,
  ], { ...baseEnv(layout), ...env });
}

/**
 * Copy the shared runner scripts into the layout (no sibling clones), source
 * the runner preamble the way every `run.sh` does and start a Deno child with
 * the `--allow-env` list the preamble produced. The child prints the path it
 * can see for the layout's library.
 */
export async function runPreambleThenDeno(layout: Layout): Promise<RunResult> {
  for (
    const name of [
      "example_runner_preamble.sh",
      "ensure_native_library.sh",
      BACKPROPAGATION_LIBRARY.script,
      NEAT_AI_LIBRARY.script,
      "ensure_neat_ai_discovery.sh",
      "ensure_neat_ai_native_scorer.sh",
    ]
  ) {
    await copyCommon(layout.tmp, name);
  }
  const child = join(layout.tmp, "print_lib.ts");
  await Deno.writeTextFile(
    child,
    `console.log(\`CHILD_LIB=\${Deno.env.get("${layout.library.envVar}") ?? ""}\`);\n`,
  );
  return await runBash([
    "-euo",
    "pipefail",
    "-c",
    'REPO_ROOT="$1"; cd "$REPO_ROOT"; source common/example_runner_preamble.sh; ' +
    '"$2" run --no-prompt --allow-env="${NEAT_AI_ENV_VARS}" "$3"; echo EXAMPLE_RAN',
    "test",
    join(layout.tmp, "Examples"),
    Deno.execPath(),
    child,
  ], {
    ...baseEnv(layout),
    DENO_DIR: Deno.env.get("DENO_DIR") ?? join(layout.tmp, "deno"),
  });
}
