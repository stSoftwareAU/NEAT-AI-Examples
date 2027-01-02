// The credential policy for every workflow and composite action (#962), and the
// behaviour that depends on it: an App push starts the required checks.

import { assert, assertEquals } from "@std/assert";
import { parse } from "@std/yaml";
import { credentialFindings } from "./workflow_credential_policy.ts";
import {
  compositeActionNames,
  loadCompositeAction,
  loadWorkflow,
  triggers,
  type Workflow,
  workflowNames,
} from "./workflow_test_utils.ts";

Deno.test("no committed workflow or composite action breaks the credential policy", async () => {
  const findings: string[] = [];
  for (const name of await workflowNames()) {
    const doc = await loadWorkflow(name);
    findings.push(...credentialFindings(doc).map((finding) => `${name}: ${finding}`));
  }
  for (const name of await compositeActionNames()) {
    const doc = await loadCompositeAction(name);
    findings.push(...credentialFindings(doc).map((finding) => `${name}: ${finding}`));
  }
  assertEquals(findings, []);
});

const GOOD = `
on:
  pull_request:
permissions:
  contents: read
jobs:
  bot:
    runs-on: ubuntu-latest
    steps:
      - name: Push
        uses: stSoftwareAU/NEAT-AI-core/.github/actions/bot-push@0000000000000000000000000000000000000000
        with:
          app-client-id: \${{ secrets.ACTIONS_PUSH_APP_CLIENT_ID }}
          app-private-key: \${{ secrets.ACTIONS_PUSH_APP_PRIVATE_KEY }}
          allow-github-token: "false"
  raise:
    runs-on: ubuntu-latest
    steps:
      - name: Mint
        id: app-token
        uses: actions/create-github-app-token@0000000000000000000000000000000000000000
        with:
          client-id: \${{ secrets.ACTIONS_PUSH_APP_CLIENT_ID }}
          private-key: \${{ secrets.ACTIONS_PUSH_APP_PRIVATE_KEY }}
          repositories: NEAT-AI-Examples
          permission-contents: write
          permission-pull-requests: write
      - name: Raise
        env:
          GH_TOKEN: \${{ steps.app-token.outputs.token }}
        run: |
          set -euo pipefail
          git -c core.hooksPath=/dev/null push origin HEAD
          gh pr create --base Develop
  probe:
    runs-on: ubuntu-latest
    outputs:
      available: \${{ steps.app.outputs.available }}
    steps:
      - id: app
        env:
          AVAILABLE: \${{ secrets.ACTIONS_PUSH_APP_CLIENT_ID != '' && secrets.ACTIONS_PUSH_APP_PRIVATE_KEY != '' }}
        run: echo "available=true"
  sync:
    needs: probe
    if: needs.probe.outputs.available == 'true'
    permissions:
      contents: write
    uses: stSoftwareAU/NEAT-AI-core/.github/workflows/deno-pin-sync.yml@0000000000000000000000000000000000000000
    secrets:
      ACTIONS_PUSH_APP_CLIENT_ID: \${{ secrets.ACTIONS_PUSH_APP_CLIENT_ID }}
      ACTIONS_PUSH_APP_PRIVATE_KEY: \${{ secrets.ACTIONS_PUSH_APP_PRIVATE_KEY }}
`;

/** GOOD with one edit; the text to replace must be there. */
function edited(from: string, to: string): Workflow {
  assert(GOOD.includes(from), `fixture no longer contains: ${from}`);
  return parse(GOOD.replace(from, () => to));
}

Deno.test("the good fixture has no findings", () => {
  assertEquals(credentialFindings(parse(GOOD)), []);
});

const PUSH = "job 'bot' step 'Push': bot-push";
const MINT = "job 'raise' step 'Mint': create-github-app-token";
const RAISE = "job 'raise' step 'Raise'";
const NO_TOKEN = `${RAISE}: writes without GH_TOKEN from an earlier create-github-app-token step`;
const CLIENT = "${{ secrets.ACTIONS_PUSH_APP_CLIENT_ID }}";
const KEY = "${{ secrets.ACTIONS_PUSH_APP_PRIVATE_KEY }}";
const UNGATED = "job 'sync': must be gated on needs.<job>.outputs.available == 'true'";
const GATE = "if: needs.probe.outputs.available == 'true'";
const ECHO = 'run: echo "available=true"';
const PROBE = "job 'probe' step 'app'";
const RAISE_ENV = "GH_TOKEN: ${{ steps.app-token.outputs.token }}";
const BOTH_SET = "${{ secrets.ACTIONS_PUSH_APP_CLIENT_ID != '' && " +
  "secrets.ACTIONS_PUSH_APP_PRIVATE_KEY != '' }}";
const OUTPUT = "available: ${{ steps.app.outputs.available }}";
const notBoth = (step: string) =>
  `job 'sync': gate job 'probe' step '${step}' must set env AVAILABLE to ${BOTH_SET}`;
const UNSEEN = `${PROBE}: writes without GH_TOKEN from an earlier create-github-app-token step`;

/** [what is broken, the text replaced, its replacement, the findings] */
const BROKEN: Array<[string, string, string, string[]]> = [
  ["another secret", ECHO, "run: echo ${{ secrets.ACTIONS_PUSH }}", [
    `${PROBE}: reads ACTIONS_PUSH`,
  ]],
  ["an indexed secret", ECHO, "run: echo ${{ secrets['OTHER'] }}", [`${PROBE}: reads OTHER`]],
  ["another case", ECHO, "run: echo ${{ SECRETS.actions_push }}", [
    `${PROBE}: reads actions_push`,
  ]],
  ["a multi-line, unclosed expression", ECHO, "run: |\n          echo ${{\n          secrets.PAT", [
    `${PROBE}: reads PAT`,
  ]],
  ["a bare step if", ECHO, `if: secrets.PAT != ''\n        ${ECHO}`, [`${PROBE}: reads PAT`]],
  ["a bare job if", GATE, `${GATE} && secrets.PAT`, [`job 'sync': reads PAT`, UNGATED]],
  ["every secret at once", ECHO, "run: echo '${{ toJSON(secrets) }}'", [
    `${PROBE}: reads secrets it does not name`,
  ]],
  ["a computed name", ECHO, "run: echo ${{ secrets[matrix.x] }}", [
    `${PROBE}: reads secrets it does not name`,
  ]],
  ["a workflow-level env", "permissions:", "env:\n  T: ${{ secrets.PAT }}\npermissions:", [
    "workflow: reads PAT",
  ]],
  ["a push PAT", "allow-github-token", "push-pat: x\n          allow-github-token", [
    `${PUSH} passes push-pat`,
  ]],
  ["a GITHUB_TOKEN fallback", 'allow-github-token: "false"', "allow-github-token: true", [
    `${PUSH} allow-github-token must be false`,
  ]],
  ["the default fallback", '          allow-github-token: "false"\n', "", [
    `${PUSH} allow-github-token must be false`,
  ]],
  ["a missing App key", `          app-private-key: ${KEY}\n`, "", [
    `${PUSH} app-private-key must be ${KEY}`,
  ]],
  ["another client id", `app-client-id: ${CLIENT}`, "app-client-id: abc", [
    `${PUSH} app-client-id must be ${CLIENT}`,
  ]],
  ["every repository", "          repositories: NEAT-AI-Examples\n", "", [
    `${MINT} repositories must be exactly NEAT-AI-Examples`,
  ]],
  ["a second repository", "repositories: NEAT-AI-Examples", "repositories: NEAT-AI-Examples,x", [
    `${MINT} repositories must be exactly NEAT-AI-Examples`,
  ]],
  [
    "no named permission",
    "          permission-contents: write\n          permission-pull-requests: write\n",
    "",
    [`${MINT} names no permission-* input, so the token gets all the App has`],
  ],
  ["a wider permission", "permission-contents", "permission-workflows", [
    `${MINT} asks for permission-workflows`,
  ]],
  ["another owner", "repositories:", "owner: x\n          repositories:", [
    `${MINT} passes owner`,
  ]],
  ["an enterprise", "repositories:", "enterprise: x\n          repositories:", [
    `${MINT} passes enterprise`,
  ]],
  ["a token left alive", "repositories:", "skip-token-revoke: true\n          repositories:", [
    `${MINT} passes skip-token-revoke`,
  ]],
  ["another key", `private-key: ${KEY}\n          repositories`, "repositories", [
    `${MINT} private-key must be ${KEY}`,
  ]],
  ["a tolerated mint failure", "id: app-token", "id: app-token\n        continue-on-error: true", [
    `${MINT} sets continue-on-error`,
  ]],
  ["contents: write", "  contents: read", "  contents: write", [
    "job 'bot': grants GITHUB_TOKEN contents: write",
    "job 'raise': grants GITHUB_TOKEN contents: write",
    "job 'probe': grants GITHUB_TOKEN contents: write",
  ]],
  ["pull-requests: write", "  bot:\n", "  bot:\n    permissions:\n      pull-requests: write\n", [
    "job 'bot': grants GITHUB_TOKEN pull-requests: write",
  ]],
  ["write-all", "  bot:\n", "  bot:\n    permissions: write-all\n", [
    "job 'bot': grants GITHUB_TOKEN write-all",
  ]],
  ["no permissions at all", "permissions:\n  contents: read\n", "", [
    "job 'bot': has no permissions block, so GITHUB_TOKEN gets the repository default",
    "job 'raise': has no permissions block, so GITHUB_TOKEN gets the repository default",
    "job 'probe': has no permissions block, so GITHUB_TOKEN gets the repository default",
  ]],
  [
    "pull-requests: write on the pin sync",
    "    permissions:\n      contents: write\n",
    "    permissions:\n      contents: write\n      pull-requests: write\n",
    ["job 'sync': grants GITHUB_TOKEN pull-requests: write"],
  ],
  [
    "write-all on the pin sync",
    "    permissions:\n      contents: write\n",
    "    permissions: write-all\n",
    [
      "job 'sync': grants GITHUB_TOKEN write-all",
    ],
  ],
  ["an ungated pin sync", `    ${GATE}\n`, "", [UNGATED]],
  ["a gate open to a missing output", GATE, "if: needs.probe.outputs.available != 'false'", [
    UNGATED,
  ]],
  ["a gate that always() opens", GATE, `if: always() || needs.probe.outputs.available == 'true'`, [
    UNGATED,
  ]],
  ["a gate on a job not needed", "needs: probe", "needs: bot", [UNGATED]],
  [
    "a third secret for core",
    "    secrets:\n",
    "    secrets:\n      EXTRA: ${{ secrets.GITHUB_TOKEN }}\n",
    ["job 'sync': must pass exactly the two push App secrets"],
  ],
  ["a GITHUB_TOKEN push", RAISE_ENV, "GH_TOKEN: ${{ github.token }}", [NO_TOKEN]],
  [
    "a fallback token",
    RAISE_ENV,
    "GH_TOKEN: ${{ steps.app-token.outputs.token || github.token }}",
    [NO_TOKEN],
  ],
  ["a token from another step", "id: app-token", "id: other", [NO_TOKEN]],
  ["a push in a job that mints nothing", ECHO, "run: |\n          git \\\n            push", [
    `${PROBE}: writes without GH_TOKEN from an earlier create-github-app-token step`,
  ]],
  ["a push through git_c", ECHO, "run: git_c -c a=b push origin", [
    `${PROBE}: writes without GH_TOKEN from an earlier create-github-app-token step`,
  ]],
  ["a pull request in a substitution", ECHO, 'run: url="$(gh pr create)"', [
    `${PROBE}: writes without GH_TOKEN from an earlier create-github-app-token step`,
  ]],
  ["a pull request with gh's repository option", ECHO, "run: gh -R o/r pr create", [UNSEEN]],
  ["a push after git's --git-dir", ECHO, "run: git --git-dir .git push", [UNSEEN]],
  ["a push under timeout", ECHO, "run: timeout 60 git push", [UNSEEN]],
  ["a gate open to one secret", "'' && secrets", "'' || secrets", [notBoth("app")]],
  ["a gate that is hard-coded", `AVAILABLE: ${BOTH_SET}`, "AVAILABLE: true", [notBoth("app")]],
  ["a gate output mapped to another step", OUTPUT, "available: ${{ steps.x.outputs.available }}", [
    notBoth("x"),
  ]],
  ["a hard-coded gate output", OUTPUT, "available: true", [
    "job 'sync': gate job 'probe' must take its available output from a step's available output",
  ]],
  ["a manual approval", "  bot:\n", "  bot:\n    environment: release\n", [
    "job 'bot': names an environment, which can wait for manual approval",
  ]],
];

for (const [what, from, to, expected] of BROKEN) {
  Deno.test(`the policy finds ${what}`, () => {
    assertEquals(credentialFindings(edited(from, to)), expected);
  });
}

Deno.test("the policy finds secrets: inherit", () => {
  const doc = parse(GOOD) as Workflow;
  doc.jobs.sync.secrets = "inherit";
  assertEquals(credentialFindings(doc), [
    "job 'sync': passes secrets: inherit",
    "job 'sync': must pass exactly the two push App secrets",
  ]);
});

Deno.test("the policy reads composite actions", () => {
  const doc = parse(`
runs:
  using: composite
  steps:
    - name: Publish
      shell: bash
      env:
        T: \${{ secrets.PAT }}
      run: git push
`);
  assertEquals(credentialFindings(doc), [
    "composite step 'Publish': reads PAT",
    "composite step 'Publish': writes without GH_TOKEN from an earlier " +
    "create-github-app-token step",
  ]);
});

const LOOK_ALIKES: Array<[string, string, string]> = [
  ["prose naming a push", ECHO, 'run: echo "then git push, or gh pr create"'],
  ["quoted prose over lines", ECHO, "run: |\n          echo 'next:\n          git push'"],
  ["a comment", ECHO, "run: |\n          true # git push; gh pr create"],
  ["the words secrets.PAT outside an expression", ECHO, "run: echo secrets.PAT"],
  ["a quoted string in an expression", ECHO, "run: echo ${{ format('secrets.PAT') }}"],
  ["a boolean false", 'allow-github-token: "false"', "allow-github-token: false"],
  ["github.token for a read", "AVAILABLE:", "T: ${{ github.token }}\n          AVAILABLE:"],
  ["a property called secrets", ECHO, "run: echo ${{ needs.x.outputs.secrets }}"],
  ["a wrapped gate", GATE, "if: ${{ needs.probe.outputs.available == 'true' }}"],
  ["a git command that reads", ECHO, "run: git -c push.default=current log"],
  ["a null step", "      - id: app\n", "      - null\n      - id: app\n"],
];

for (const [what, from, to] of LOOK_ALIKES) {
  Deno.test(`the policy accepts ${what}`, () => {
    assertEquals(credentialFindings(edited(from, to)), []);
  });
}

/** The job names branch protection requires on a pull request. */
const REQUIRED_CHECKS = [
  "Scan for secrets",
  "Run quality checks",
  "Lint shell scripts",
  "SAST scan",
  "Review dependency changes",
  "Lint Markdown",
  "Auto-bump Deno dependencies on PR",
  "Lint GitHub Actions workflows",
];

Deno.test("an App push or pull request starts every required check", async () => {
  const started: string[] = [];
  for (const name of await workflowNames()) {
    const wf = await loadWorkflow(name);
    const on = triggers(wf);
    if (!("pull_request" in on)) continue;
    const types = (on.pull_request as { types?: string[] } | null)?.types;
    if (types && !(types.includes("synchronize") && types.includes("opened"))) continue;
    for (const job of Object.values(wf.jobs as Record<string, { name?: string }>)) {
      started.push(String(job.name));
    }
  }
  assertEquals(REQUIRED_CHECKS.filter((check) => !started.includes(check)), []);
});

Deno.test("the pin sync runs on pull requests", async () => {
  assert("pull_request" in triggers(await loadWorkflow("deno-pin-sync.yml")));
});
