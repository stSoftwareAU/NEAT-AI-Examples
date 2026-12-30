import { assert, assertEquals, assertStringIncludes } from "@std/assert";
import { dirname, fromFileUrl, join } from "@std/path";
import { parse } from "@std/yaml";

/**
 * Verify quality/run_filtered_test.sh fails when its filter runs no test, and
 * that quality.sh and the CI workflow run every MNIST serial test through it
 * (Issue #948).
 *
 * `deno test --filter` exits 0 when nothing matches, so a renamed test used to
 * drop out of CI without a red tick. The script tests drive the wrapper over
 * tiny fixtures. The wiring tests run the real serial section of each gate in
 * a fixture tree that holds one trivial test per real test name.
 */

const REPO = dirname(fromFileUrl(import.meta.url));
const WRAPPER = "quality/run_filtered_test.sh";
const QUALITY_SCRIPT = "quality.sh";
const QUALITY_WORKFLOW = ".github/workflows/quality.yml";
const SERIAL_FILES = [
  "mnist_classification/evolve_integration_test.ts",
  "mnist_classification/exploration_campaign_driver_test.ts",
];
// Stands in for the flags each gate builds earlier; enough for the fixture tests.
const SERIAL_FLAGS = "DENO_TEST_FLAGS=(--no-check --allow-read --allow-write --reporter=dot)";
const SECTION_START = "EVOLVE_INTEGRATION_FILTERS=(";
const SECTION_END = "# --- Example Programs ---";
const SOURCES = ["quality.sh", "CI workflow"] as const;
type Source = (typeof SOURCES)[number];

const decoder = new TextDecoder();

interface Run {
  code: number;
  stdout: string;
  stderr: string;
}

/** Run `body` in a fresh temp dir and remove it afterwards. */
function withTempDir<T>(body: (dir: string) => T): T {
  const dir = Deno.makeTempDirSync({ prefix: "filtered_test_" });
  try {
    return body(dir);
  } finally {
    Deno.removeSync(dir, { recursive: true });
  }
}

/** Run a command with NO_COLOR set and deno's own directory first on PATH. */
function run(cmd: string, args: string[], cwd: string): Run {
  const out = new Deno.Command(cmd, {
    args,
    cwd,
    env: {
      NO_COLOR: "1",
      PATH: `${dirname(Deno.execPath())}:${Deno.env.get("PATH") ?? ""}`,
    },
    stdin: "null",
  }).outputSync();
  return {
    code: out.code,
    stdout: decoder.decode(out.stdout),
    stderr: decoder.decode(out.stderr),
  };
}

function wrapper(dir: string, args: string[]): Run {
  return run("bash", [join(REPO, WRAPPER), ...args], dir);
}

function all(r: Run): string {
  return r.stdout + r.stderr;
}

/** Decode the XML entities deno writes into attributes; `&amp;` goes last. */
function unescapeXml(s: string): string {
  return s
    .replaceAll("&lt;", "<")
    .replaceAll("&gt;", ">")
    .replaceAll("&quot;", '"')
    .replaceAll("&apos;", "'")
    .replaceAll("&#39;", "'")
    .replaceAll("&amp;", "&");
}

/** Real test names per serial file, read from deno's JUnit report. */
let realNames: Map<string, string[]> | undefined;

function serialTestNames(): Map<string, string[]> {
  if (!realNames) {
    realNames = new Map(SERIAL_FILES.map((file) => [file, listTestNames(file)]));
  }
  return realNames;
}

function listTestNames(file: string): string[] {
  return withTempDir((dir) => {
    const report = join(dir, "junit.xml");
    const out = new Deno.Command(Deno.execPath(), {
      args: [
        "test",
        "--frozen",
        "--no-check",
        "--allow-read",
        "--allow-env",
        "--allow-net",
        "--allow-ffi",
        `--junit-path=${report}`,
        "--filter",
        "no test matches this filter",
        file,
      ],
      cwd: REPO,
      env: { NO_COLOR: "1" },
      stdin: "null",
    }).outputSync();
    assertEquals(out.code, 0, decoder.decode(out.stderr));
    const xml = Deno.readTextFileSync(report);
    const names = [...xml.matchAll(/<testcase name="([^"]*)"/g)].map((m) => unescapeXml(m[1]));
    assert(names.length > 0, `no test names read from ${file}`);
    return names;
  });
}

/** Fixture tree: the wrapper plus one trivial test per real name in each file. */
function serialFixture(dir: string, renameLastIn?: string): void {
  Deno.mkdirSync(join(dir, "quality"));
  Deno.mkdirSync(join(dir, "mnist_classification"));
  const copy = join(dir, WRAPPER);
  Deno.copyFileSync(join(REPO, WRAPPER), copy);
  Deno.chmodSync(copy, 0o755);
  for (const [file, names] of serialTestNames()) {
    const body = names
      .map((name, i) => {
        const last = i === names.length - 1;
        const shown = file === renameLastIn && last ? "renamed test" : name;
        const quoted = JSON.stringify(shown);
        return `Deno.test(${quoted}, () => Deno.writeTextFileSync("ran.log", ${quoted} + "\\n", { append: true }));\n`;
      })
      .join("");
    Deno.writeTextFileSync(join(dir, file), body);
  }
}

/** The serial section of a gate, with a prelude that makes it runnable alone. */
function sectionScript(source: Source): string {
  if (source === "quality.sh") {
    const text = Deno.readTextFileSync(join(REPO, QUALITY_SCRIPT));
    const start = text.indexOf(SECTION_START);
    const end = text.indexOf(SECTION_END);
    assert(start >= 0, `${QUALITY_SCRIPT} must contain ${SECTION_START}`);
    assert(end > start, `${QUALITY_SCRIPT} must contain ${SECTION_END} after the section`);
    return `set -euo pipefail\nFAILED=0\n${SERIAL_FLAGS}\n${
      text.slice(start, end)
    }\nexit "\${FAILED}"\n`;
  }
  // deno-lint-ignore no-explicit-any
  const wf: any = parse(Deno.readTextFileSync(join(REPO, QUALITY_WORKFLOW)));
  const runs: string[] = Object.values(wf.jobs)
    // deno-lint-ignore no-explicit-any
    .flatMap((job: any) => job.steps ?? [])
    // deno-lint-ignore no-explicit-any
    .map((step: any) => step.run)
    .filter((r: unknown): r is string => typeof r === "string" && r.includes(SECTION_START));
  assertEquals(runs.length, 1, `exactly one workflow step should contain ${SECTION_START}`);
  return `set -euo pipefail\n${SERIAL_FLAGS}\n${runs[0].slice(runs[0].indexOf(SECTION_START))}`;
}

function runSection(source: Source, dir: string): Run {
  return run("bash", ["-c", sectionScript(source)], dir);
}

// --- Script behaviour -------------------------------------------------------

Deno.test("wrapper: a filter starting with dashes selects its test and passes", () => {
  withTempDir((dir) => {
    Deno.writeTextFileSync(
      join(dir, "dash_test.ts"),
      `Deno.test("reports --timeout on the outcome", () => {});\n`,
    );
    const r = wrapper(dir, ["dash_test.ts", "--timeout on"]);
    assertEquals(r.code, 0, all(r));
    assertStringIncludes(all(r), "1 passed");
  });
});

Deno.test("wrapper: a filter matching no test fails, naming the filter and file", () => {
  withTempDir((dir) => {
    Deno.writeTextFileSync(
      join(dir, "other_test.ts"),
      `Deno.test("alpha passes", () => {});\nDeno.test("beta passes", () => {});\n`,
    );
    const none = wrapper(dir, ["other_test.ts", "gamma matches nothing"]);
    assert(none.code !== 0, all(none));
    assertStringIncludes(none.stderr, "gamma matches nothing");
    assertStringIncludes(none.stderr, "other_test.ts");
    assertStringIncludes(none.stderr, "ran no test");
    // The same fixture passes once the filter selects a test.
    const some = wrapper(dir, ["other_test.ts", "alpha"]);
    assertEquals(some.code, 0, all(some));
  });
});

Deno.test("wrapper: a filter that selects only an ignored test fails", () => {
  withTempDir((dir) => {
    Deno.writeTextFileSync(
      join(dir, "ignored_test.ts"),
      `Deno.test({ name: "parked test", ignore: true, fn: () => {} });\n`,
    );
    const r = wrapper(dir, ["ignored_test.ts", "parked test"]);
    assert(r.code !== 0, all(r));
    assertStringIncludes(r.stderr, "ran no test");
  });
});

Deno.test("wrapper: a look-alike summary line does not count as a test that ran", () => {
  withTempDir((dir) => {
    Deno.writeTextFileSync(
      join(dir, "chatty_test.ts"),
      `console.log("ok | 9 passed | 0 failed");\nDeno.test("real test", () => {});\n`,
    );
    const r = wrapper(dir, ["chatty_test.ts", "no such test"]);
    assertStringIncludes(r.stdout, "ok | 9 passed", "the look-alike line must be printed");
    assert(r.code !== 0, all(r));
    assertStringIncludes(r.stderr, "ran no test");
  });
});

Deno.test("wrapper: a selected test that fails keeps deno's status and message", () => {
  withTempDir((dir) => {
    Deno.writeTextFileSync(
      join(dir, "failing_test.ts"),
      `Deno.test("selected fails", () => { throw new Error("boom on purpose"); });\n` +
        `Deno.test("unselected", () => {});\n`,
    );
    const r = wrapper(dir, ["failing_test.ts", "selected fails"]);
    assertEquals(r.code, 1, all(r));
    assertStringIncludes(all(r), "boom on purpose");
    assert(!all(r).includes("ran no test"), all(r));
  });
});

Deno.test("wrapper: a missing or empty filter exits 2 with usage", () => {
  withTempDir((dir) => {
    const missing = wrapper(dir, ["dash_test.ts"]);
    assertEquals(missing.code, 2, all(missing));
    assertStringIncludes(missing.stderr, "Usage");
    assertEquals(wrapper(dir, ["dash_test.ts", ""]).code, 2);
  });
});

Deno.test("wrapper: a run that writes no JUnit report fails", () => {
  withTempDir((dir) => {
    Deno.writeTextFileSync(
      join(dir, "passing_test.ts"),
      `Deno.test("alpha passes", () => {});\n`,
    );
    // --help makes deno print its usage and exit 0 without writing a report.
    const helped = wrapper(dir, ["passing_test.ts", "alpha", "--help"]);
    assertEquals(helped.code, 1, all(helped));
    assertStringIncludes(helped.stderr, "wrote no JUnit report");
    assertEquals(wrapper(dir, ["passing_test.ts", "alpha"]).code, 0);
  });
});

// --- Wiring: real serial section of each gate -------------------------------

for (const source of SOURCES) {
  Deno.test(`${source}: every MNIST serial test is run by some filter`, () => {
    withTempDir((dir) => {
      serialFixture(dir);
      const r = runSection(source, dir);
      assertEquals(r.code, 0, all(r));
      const ran = new Set(
        Deno.readTextFileSync(join(dir, "ran.log")).split("\n").filter((l) => l !== ""),
      );
      const expected = new Set([...serialTestNames().values()].flat());
      assertEquals([...ran].sort(), [...expected].sort());
    });
  });

  for (const file of SERIAL_FILES) {
    Deno.test(`${source}: renaming the last test of ${file} fails the section`, () => {
      withTempDir((dir) => {
        serialFixture(dir, file);
        const r = runSection(source, dir);
        assert(r.code !== 0, all(r));
        assertStringIncludes(all(r), "ran no test");
        assertStringIncludes(all(r), file);
      });
    });
  }
}
