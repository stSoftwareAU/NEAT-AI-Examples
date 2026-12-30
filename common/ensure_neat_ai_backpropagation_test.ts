/**
 * Behavioural checks for `common/ensure_neat_ai_backpropagation.sh`: the
 * example runners must find NEAT-AI's Rust training library, or stop with
 * instructions rather than evolving without training.
 *
 * The throw-away layout each test runs in comes from
 * `common/native_library_fixture.ts`.
 */
import { assert, assertEquals, assertStringIncludes } from "@std/assert";
import { join } from "@std/path";
import {
  BACKPROPAGATION_LIBRARY,
  installFakeLibrary,
  makeLayout,
  NEAT_AI_LIBRARY,
  runHelper,
  runPreambleThenDeno,
} from "./native_library_fixture.ts";

Deno.test("backprop helper stops with instructions when the library is nowhere", async () => {
  const layout = await makeLayout(BACKPROPAGATION_LIBRARY);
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
  const layout = await makeLayout(BACKPROPAGATION_LIBRARY);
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
  const layout = await makeLayout(BACKPROPAGATION_LIBRARY);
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
  const layout = await makeLayout(BACKPROPAGATION_LIBRARY);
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
  const layout = await makeLayout(BACKPROPAGATION_LIBRARY);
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
  const layout = await makeLayout(BACKPROPAGATION_LIBRARY);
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

Deno.test("an example started through the runner preamble can read the training library path", async () => {
  const layout = await makeLayout(BACKPROPAGATION_LIBRARY);
  try {
    const lib = join(layout.cargoHome, "lib", "libneat_ai_backpropagation.so");
    await Deno.writeTextFile(lib, "");
    await installFakeLibrary(layout, NEAT_AI_LIBRARY);
    const result = await runPreambleThenDeno(layout);
    assertEquals(result.code, 0, result.stderr);
    assertStringIncludes(result.stdout, `CHILD_LIB=${lib}`);
    assertStringIncludes(result.stdout, "EXAMPLE_RAN");
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});

Deno.test("the runner preamble stops before the example when the training library is missing", async () => {
  const layout = await makeLayout(BACKPROPAGATION_LIBRARY);
  try {
    await installFakeLibrary(layout, NEAT_AI_LIBRARY);
    const result = await runPreambleThenDeno(layout);
    assert(result.code !== 0, "a missing training library must stop the runner");
    assert(!result.stdout.includes("CHILD_LIB="), "the example must not start");
    assertStringIncludes(result.stderr, "libneat_ai_backpropagation");
  } finally {
    await Deno.remove(layout.tmp, { recursive: true });
  }
});
