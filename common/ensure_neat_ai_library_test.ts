/**
 * Behavioural checks for `common/ensure_neat_ai_library.sh`: the example
 * runners must find NEAT-AI's own Rust library, or stop with instructions.
 *
 * The throw-away layout each test runs in comes from
 * `common/native_library_fixture.ts`.
 */
import { assert, assertEquals, assertStringIncludes } from "@std/assert";
import { join } from "@std/path";
import {
  BACKPROPAGATION_LIBRARY,
  installFakeLibrary,
  type Layout,
  makeLayout,
  NEAT_AI_LIBRARY,
  runHelper,
  runPreambleThenDeno,
} from "./native_library_fixture.ts";

async function withLayout(body: (layout: Layout) => Promise<void>): Promise<void> {
  const layout = await makeLayout(NEAT_AI_LIBRARY);
  try {
    await body(layout);
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
}

/** Create a sibling `NEAT-AI` clone whose scripts/runlib.sh runs `script`. */
async function makeSiblingClone(layout: Layout, script: string): Promise<void> {
  const scripts = join(layout.tmp, "NEAT-AI", "scripts");
  await Deno.mkdir(scripts, { recursive: true });
  await Deno.writeTextFile(join(scripts, "runlib.sh"), `#!/bin/bash\n${script}\n`);
  await Deno.chmod(join(scripts, "runlib.sh"), 0o755);
}

Deno.test("library helper stops with instructions when the library is nowhere", () =>
  withLayout(async (layout) => {
    const result = await runHelper(layout);
    assert(result.code !== 0, "a missing library must stop the run");
    assertStringIncludes(result.stderr, "(libneat_ai)");
    // The newline matters: NEAT-AI is a prefix of the other repository names.
    assertStringIncludes(result.stderr, "git clone https://github.com/stSoftwareAU/NEAT-AI\n");
  }));

Deno.test("library helper uses a library already installed in CARGO_HOME/lib", () =>
  withLayout(async (layout) => {
    const lib = await installFakeLibrary(layout);
    const result = await runHelper(layout);
    assertEquals(result.code, 0, result.stderr);
    assertStringIncludes(result.stdout, `LIB=${lib}`);
  }));

Deno.test("the training library alone does not satisfy the library helper", () =>
  withLayout(async (layout) => {
    await installFakeLibrary(layout, BACKPROPAGATION_LIBRARY);
    const result = await runHelper(layout);
    assert(result.code !== 0, "libneat_ai_backpropagation is not libneat_ai");
    assertStringIncludes(result.stderr, "(libneat_ai)");
  }));

Deno.test("library helper builds a sibling clone, then points NEAT-AI at the result", () =>
  withLayout(async (layout) => {
    const lib = join(layout.cargoHome, "lib", "libneat_ai.so");
    await makeSiblingClone(layout, `touch '${lib}'\nprintf '%s\\n' '${lib}'`);
    const result = await runHelper(layout);
    assertEquals(result.code, 0, result.stderr);
    // runlib's own stdout must not leak into the caller's stdout.
    assertEquals(result.stdout.trim(), `LIB=${lib}`);
  }));

Deno.test("library helper stops when the sibling clone fails to build", () =>
  withLayout(async (layout) => {
    // A stale library must not hide the failed build.
    await installFakeLibrary(layout);
    await makeSiblingClone(layout, "exit 7");
    const result = await runHelper(layout);
    assert(result.code !== 0, "a failed build must stop the run");
    assertStringIncludes(result.stderr, "failed");
  }));

Deno.test("library helper asks for an old sibling clone to be updated", () =>
  withLayout(async (layout) => {
    await installFakeLibrary(layout);
    await Deno.mkdir(join(layout.tmp, "NEAT-AI"));
    const result = await runHelper(layout);
    assert(result.code !== 0, "a clone without scripts/runlib.sh must stop the run");
    assertStringIncludes(result.stderr, "update the clone");
  }));

Deno.test("library helper honours a NEAT_AI_LIB_PATH that names a file", () =>
  withLayout(async (layout) => {
    const lib = join(layout.tmp, "custom.so");
    await Deno.writeTextFile(lib, "");
    const result = await runHelper(layout, { NEAT_AI_LIB_PATH: lib });
    assertEquals(result.code, 0, result.stderr);
    assertStringIncludes(result.stdout, `LIB=${lib}`);
  }));

Deno.test("library helper turns a NEAT_AI_LIB_PATH folder into the library inside it", () =>
  withLayout(async (layout) => {
    const folder = join(layout.tmp, "artefact");
    await Deno.mkdir(folder);
    const lib = join(folder, "libneat_ai.so");
    await Deno.writeTextFile(lib, "");
    const result = await runHelper(layout, { NEAT_AI_LIB_PATH: folder });
    assertEquals(result.code, 0, result.stderr);
    assertEquals(result.stdout.trim(), `LIB=${lib}`);
  }));

Deno.test("library helper rejects a NEAT_AI_LIB_PATH folder without the library", () =>
  withLayout(async (layout) => {
    await installFakeLibrary(layout);
    const folder = join(layout.tmp, "empty");
    await Deno.mkdir(folder);
    const result = await runHelper(layout, { NEAT_AI_LIB_PATH: folder });
    assert(result.code !== 0, "a wrong override must stop the run");
    assertStringIncludes(result.stderr, folder);
    assertStringIncludes(result.stderr, "not a file");
  }));

Deno.test("library helper rejects a NEAT_AI_LIB_PATH that does not exist", () =>
  withLayout(async (layout) => {
    await installFakeLibrary(layout);
    const missing = join(layout.tmp, "missing.so");
    const result = await runHelper(layout, { NEAT_AI_LIB_PATH: missing });
    assert(result.code !== 0, "a wrong override must stop the run");
    assertStringIncludes(result.stderr, missing);
    assertStringIncludes(result.stderr, "not a file");
  }));

Deno.test("an example started through the runner preamble can read the NEAT-AI library path", () =>
  withLayout(async (layout) => {
    await installFakeLibrary(layout, BACKPROPAGATION_LIBRARY);
    const lib = await installFakeLibrary(layout);
    const result = await runPreambleThenDeno(layout);
    assertEquals(result.code, 0, result.stderr);
    assertStringIncludes(result.stdout, `CHILD_LIB=${lib}`);
    assertStringIncludes(result.stdout, "EXAMPLE_RAN");
  }));

Deno.test("the runner preamble stops before the example when the NEAT-AI library is missing", () =>
  withLayout(async (layout) => {
    await installFakeLibrary(layout, BACKPROPAGATION_LIBRARY);
    const result = await runPreambleThenDeno(layout);
    assert(result.code !== 0, "a missing library must stop the runner");
    assert(!result.stdout.includes("CHILD_LIB="), "the example must not start");
    assertStringIncludes(result.stderr, "(libneat_ai)");
  }));
