// The `run:` scripts of the CI writers, taken from the committed workflows and
// run with bash (#962).

import { assert, assertEquals, assertExists, assertNotEquals } from "@std/assert";
import { loadWorkflow, type Workflow } from "./workflow_test_utils.ts";

const APP_SECRETS = ["ACTIONS_PUSH_APP_CLIENT_ID", "ACTIONS_PUSH_APP_PRIVATE_KEY"];
const CORE_FILES = [".deno-version", "scripts/check-deno-pin.sh"];
const TOKEN = "test-app-token-value";
/** The git on PATH, found once, for the wrapper that stands in front of it. */
const GIT = new TextDecoder().decode(
  new Deno.Command("bash", { args: ["-c", "command -v git"] }).outputSync().stdout,
).trim();

type Env = Record<string, string>;

interface Result {
  code: number;
  output: string;
}

async function steps(file: string, job: string): Promise<Workflow[]> {
  const wf = await loadWorkflow(file);
  assertExists(wf.jobs[job], `${file} must declare job '${job}'`);
  return wf.jobs[job].steps;
}

async function step(file: string, job: string, name: string): Promise<Workflow> {
  const found = (await steps(file, job)).find((s) => s.name === name);
  assertExists(found, `${file} job '${job}' must have step '${name}'`);
  return found;
}

/** Runs `script` with bash and nothing of the caller's environment but PATH. */
async function bash(script: string, cwd: string, env: Env = {}, bin = ""): Promise<Result> {
  const path = Deno.env.get("PATH") ?? "/usr/bin:/bin";
  const out = await new Deno.Command("bash", {
    args: ["-c", script],
    cwd,
    clearEnv: true,
    env: {
      PATH: bin ? `${bin}:${path}` : path,
      HOME: cwd,
      GIT_CONFIG_GLOBAL: "/dev/null",
      GIT_CONFIG_NOSYSTEM: "1",
      ...env,
    },
    stdin: "null",
  }).output();
  const decoder = new TextDecoder();
  return { code: out.code, output: decoder.decode(out.stdout) + decoder.decode(out.stderr) };
}

async function ok(script: string, cwd: string): Promise<string> {
  const result = await bash(script, cwd);
  assertEquals(result.code, 0, result.output);
  return result.output.trim();
}

function stub(dir: string, name: string, script: string): void {
  Deno.mkdirSync(dir, { recursive: true });
  Deno.writeTextFileSync(`${dir}/${name}`, `#!/usr/bin/env bash\n${script}\n`);
  Deno.chmodSync(`${dir}/${name}`, 0o755);
}

async function inTempDir(body: (dir: string) => Promise<void>): Promise<void> {
  const dir = Deno.makeTempDirSync();
  try {
    await body(dir);
  } finally {
    Deno.removeSync(dir, { recursive: true });
  }
}

Deno.test("pin sync reports whether the push App's secrets are set", async () => {
  const look = await step(
    "deno-pin-sync.yml",
    "push-credentials",
    "Look for the push App's secrets",
  );
  await inTempDir(async (dir) => {
    for (const available of ["true", "false"]) {
      const output = `${dir}/output-${available}`;
      const result = await bash(look.run, dir, { AVAILABLE: available, GITHUB_OUTPUT: output });
      assertEquals(result.code, 0, result.output);
      assertEquals(Deno.readTextFileSync(output), `available=${available}\n`);
    }
  });
});

Deno.test("pin sync compares the copies only when the App is unavailable", async () => {
  const later = (await steps("deno-pin-sync.yml", "push-credentials")).slice(1);
  assertEquals(later.map((s) => s.if), Array(2).fill("steps.app.outputs.available != 'true'"));
});

/**
 * Runs the read-only comparison. `core` is what NEAT-AI-core serves: a missing
 * file makes the stub `gh` fail, as the real one does on a 404.
 */
async function comparePins(core: Env, actor = "someone"): Promise<Result> {
  const compare = await step(
    "deno-pin-sync.yml",
    "push-credentials",
    "Require current copies when nothing can be pushed",
  );
  let result: Result | undefined;
  await inTempDir(async (dir) => {
    Deno.mkdirSync(`${dir}/repo/scripts`, { recursive: true });
    Deno.mkdirSync(`${dir}/core/scripts`, { recursive: true });
    Deno.mkdirSync(`${dir}/runner`);
    for (const file of CORE_FILES) {
      Deno.writeTextFileSync(`${dir}/repo/${file}`, `current ${file}\n`);
      if (file in core) Deno.writeTextFileSync(`${dir}/core/${file}`, core[file]);
    }
    const api = "repos/stSoftwareAU/NEAT-AI-core/contents";
    stub(
      `${dir}/bin`,
      "gh",
      `[[ "$1 $2 $3" == "api -H Accept: application/vnd.github.raw" ]] || exit 2
case "$4" in
  "${api}/.deno-version?ref=Develop") cat "${dir}/core/.deno-version" ;;
  "${api}/scripts/check-deno-pin.sh?ref=Develop") cat "${dir}/core/scripts/check-deno-pin.sh" ;;
  *) exit 1 ;;
esac`,
    );
    result = await bash(
      compare.run,
      `${dir}/repo`,
      { GITHUB_ACTOR: actor, RUNNER_TEMP: `${dir}/runner`, GH_TOKEN: TOKEN },
      `${dir}/bin`,
    );
  });
  return result!;
}

const CURRENT: Env = Object.fromEntries(CORE_FILES.map((file) => [file, `current ${file}\n`]));
const STALE: Env = { ...CURRENT, ".deno-version": "newer\n" };

Deno.test("pin sync without the App passes current copies", async () => {
  const result = await comparePins(CURRENT);
  assertEquals(result.code, 0, result.output);
});

Deno.test("pin sync without the App fails a stale copy and names the secrets", async () => {
  const result = await comparePins(STALE);
  assertEquals(result.code, 1, result.output);
  assert(result.output.includes("::error title=Deno pin not synced::"), result.output);
  assert(result.output.includes(".deno-version"), result.output);
  assert(!result.output.includes("check-deno-pin.sh"), result.output);
  for (const name of APP_SECRETS) assert(result.output.includes(name), result.output);
});

Deno.test("pin sync only warns about a stale copy on a Dependabot run", async () => {
  const result = await comparePins(STALE, "dependabot[bot]");
  assertEquals(result.code, 0, result.output);
  assert(result.output.includes("::warning title=Deno pin not synced::"), result.output);
});

Deno.test("pin sync fails when core cannot be fetched, without calling it stale", async () => {
  const result = await comparePins({ ".deno-version": CURRENT[".deno-version"] });
  assertEquals(result.code, 1, result.output);
  assert(result.output.includes("::error"), result.output);
  assert(!result.output.includes("Deno pin not synced"), result.output);
});

Deno.test("pin sync fails on an empty copy from core", async () => {
  const result = await comparePins({ ...CURRENT, ".deno-version": "" }, "dependabot[bot]");
  assertEquals(result.code, 1, result.output);
  assert(!result.output.includes("Deno pin not synced"), result.output);
});

const SECURITY = "deno-security-update.yml";
const AUTHOR = "git -c user.name=t -c user.email=t@example.invalid -c core.hooksPath=/dev/null";

/** A repository in `dir/work` holding the two manifests and one other file. */
async function makeRepository(dir: string): Promise<string> {
  const work = `${dir}/work`;
  Deno.mkdirSync(work);
  for (const file of ["deno.json", "deno.lock", "other.txt"]) {
    Deno.writeTextFileSync(`${work}/${file}`, "before\n");
  }
  await ok(`git init -q && git add -A && ${AUTHOR} commit -qm base`, work);
  return work;
}

interface Push extends Result {
  base: string;
  branch: string;
  /** The stub `gh pr create` call, if one was made. */
  call: string | undefined;
  /** What git's credential helpers answered for github.com as it pushed. */
  credential: string;
  /** The one-line log and file list of the pushed branch. */
  pushed: () => Promise<string[]>;
}

async function pushAdvisory(
  prepare: (work: string, dir: string) => Promise<void>,
  check: (push: Push) => Promise<void>,
): Promise<void> {
  const raise = await step(
    SECURITY,
    "open-pull-request",
    "Push the advisory branch and open its pull request",
  );
  await inTempDir(async (dir) => {
    const work = await makeRepository(dir);
    const origin = `${dir}/origin.git`;
    await ok(`git init -q --bare "${origin}" && git remote add origin "${origin}"`, work);
    for (const file of ["deno.json", "deno.lock", "other.txt"]) {
      Deno.writeTextFileSync(`${work}/${file}`, "after\n");
    }
    // `auth git-credential get` answers as the real one does (observed; cli/cli
    // pkg/cmd/auth/gitcredential/helper.go).
    stub(
      `${dir}/bin`,
      "gh",
      `if [[ "$*" == "auth git-credential get" ]]; then
  cat >/dev/null
  printf 'protocol=https\\nhost=github.com\\nusername=x-access-token\\npassword=%s\\n' "$GH_TOKEN"
elif [[ "$1 $2" == "pr create" ]]; then
  printf '%s\\n' "GH_TOKEN=$GH_TOKEN" "$@" >"${dir}/call"
else
  echo "stub gh: unexpected call: $*" >&2
  exit 1
fi`,
    );
    // The push goes to a local remote, which asks for no credential, so the
    // wrapper asks for github.com's with the push's own options first.
    stub(
      `${dir}/bin`,
      "git",
      `options=()
while [[ "\${1-}" == -* ]]; do
  if [[ "$1" == "-c" || "$1" == "-C" ]]; then
    options+=("$1" "$2")
    shift 2
  else
    options+=("$1")
    shift
  fi
done
if [[ "\${1-}" == "push" ]]; then
  printf 'protocol=https\\nhost=github.com\\n\\n' |
    GIT_TERMINAL_PROMPT=0 GIT_ASKPASS=false "${GIT}" \${options[@]+"\${options[@]}"} \\
      credential fill >"${dir}/credential" 2>&1
fi
exec "${GIT}" \${options[@]+"\${options[@]}"} "$@"`,
    );
    const base = await ok("git rev-parse HEAD", work);
    await prepare(work, dir);
    const branch = "security/deno-advisory-42";
    // The step's literal `env:` rows, as the runner would set them.
    const literal = Object.fromEntries(
      Object.entries(raise.env as Env).filter(([, value]) => !value.includes("${{")),
    );
    const env = { ...literal, GH_TOKEN: TOKEN, BRANCH: branch };
    const result = await bash(raise.run, work, env, `${dir}/bin`);
    const recorded = (name: string) => {
      try {
        return Deno.readTextFileSync(`${dir}/${name}`);
      } catch (error) {
        if (!(error instanceof Deno.errors.NotFound)) throw error;
        return undefined;
      }
    };
    const call = recorded("call");
    const credential = recorded("credential") ?? "";
    const pushed = async () => {
      const git = `git --git-dir="${origin}"`;
      return [
        await ok(`${git} log --format=%P "${base}..${branch}"`, dir),
        await ok(`${git} diff --name-only "${base}" "${branch}"`, dir),
        await ok(`${git} log --format='%an <%ae>, %cn <%ce>' "${base}..${branch}"`, dir),
      ];
    };
    await check({ ...result, base, branch, call, credential, pushed });
  });
}

async function assertRaised(push: Push): Promise<void> {
  assertEquals(push.code, 0, push.output);
  // One new commit by the Actions bot, its parent the base, holding the two
  // manifests alone.
  const bot = "github-actions[bot] <41898282+github-actions[bot]@users.noreply.github.com>";
  assertEquals(await push.pushed(), [push.base, "deno.json\ndeno.lock", `${bot}, ${bot}`]);
  assertExists(push.call, "gh pr create was not called");
  assert(push.call.includes(`--base\nDevelop\n--head\n${push.branch}\n`), push.call);
  assert(push.call.startsWith(`GH_TOKEN=${TOKEN}\n`), push.call);
  assert(!push.output.includes(TOKEN), push.output);
  const answer = push.credential.split("\n");
  assert(answer.includes("username=x-access-token"), push.credential);
  assert(answer.includes(`password=${TOKEN}`), push.credential);
}

Deno.test("the security update pushes only the manifests and opens its pull request", async () => {
  await pushAdvisory(async () => {}, assertRaised);
});

Deno.test("the security update pushes with git hooks off", async () => {
  await pushAdvisory((work) => {
    for (const hook of ["pre-commit", "pre-push"]) stub(`${work}/.git/hooks`, hook, "exit 1");
    return Promise.resolve();
  }, assertRaised);
});

Deno.test("the security update opens no pull request when the push fails", async () => {
  await pushAdvisory(
    async (work, dir) => {
      await ok(`git remote set-url origin "${dir}/missing.git"`, work);
    },
    (push) => {
      assertNotEquals(push.code, 0, push.output);
      assertEquals(push.call, undefined);
      assert(!push.output.includes(TOKEN), push.output);
      return Promise.resolve();
    },
  );
});

Deno.test("the security update reports whether bump-deps.sh changed a manifest", async () => {
  const bump = await step(SECURITY, "security-update", "Fast-track the security patch");
  for (const changes of [true, false]) {
    await inTempDir(async (dir) => {
      const work = await makeRepository(dir);
      Deno.writeTextFileSync(
        `${work}/bump-deps.sh`,
        changes ? "echo after >deno.lock\n" : "true\n",
      );
      const output = `${dir}/output`;
      const result = await bash(bump.run, work, { GITHUB_OUTPUT: output });
      assertEquals(result.code, 0, result.output);
      const base = await ok("git rev-parse HEAD", work);
      assertEquals(
        Deno.readTextFileSync(output),
        changes ? `patched=true\nbase=${base}\n` : "patched=false\n",
      );
    });
  }
});

for (const [file, job] of [[SECURITY, "open-pull-request"], ["deno-outdated.yml", "push-bump"]]) {
  Deno.test(`${file} takes only the two manifests out of the artefact`, async () => {
    const copy = await step(file, job, "Copy the two manifests into place");
    await inTempDir(async (dir) => {
      const work = await makeRepository(dir);
      const artefact = `${work}/.bump-artefact`;
      stub(`${artefact}/.git/hooks`, "pre-commit", "exit 1");
      for (const name of ["deno.json", "deno.lock", "other.txt"]) {
        Deno.writeTextFileSync(`${artefact}/${name}`, "after\n");
      }
      const result = await bash(copy.run, work);
      assertEquals(result.code, 0, result.output);
      // Untracked files are listed too, so the artefact directory must be gone.
      assertEquals(
        await ok("git status --porcelain --untracked-files=all", work),
        "M deno.json\n M deno.lock",
      );
      await ok("test ! -e .bump-artefact && test ! -e .git/hooks/pre-commit", work);
    });
  });
}

/** [workflow, job, writer step id, explain step name] */
const EXPLAINED: Array<[string, string, string, string]> = [
  ["deno-outdated.yml", "push-bump", "push", "Explain a push that failed"],
  [SECURITY, "open-pull-request", "app-token", "Explain a token that could not be minted"],
];

for (const [file, job, id, name] of EXPLAINED) {
  Deno.test(`${file} explains a failed ${id} step and lets it fail the job`, async () => {
    const all = await steps(file, job);
    const writer = all.findIndex((s) => s.id === id);
    const explain = all.findIndex((s) => s.name === name);
    assert(writer >= 0 && explain > writer, `'${name}' must follow the '${id}' step`);
    assertEquals(all[explain].if, `failure() && steps.${id}.outcome == 'failure'`);
    assert(all.every((s) => s["continue-on-error"] === undefined));
    await inTempDir(async (dir) => {
      const result = await bash(all[explain].run, dir);
      assertEquals(result.code, 0, result.output);
      assert(result.output.includes("::error title="), result.output);
      for (const secret of APP_SECRETS) assert(result.output.includes(secret), result.output);
    });
  });
}
