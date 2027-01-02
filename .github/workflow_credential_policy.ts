// Which credentials CI may hold, and how its writers must use them (#962).
//
// Routine writes use only a short-lived token minted from the push App for this
// repository. `credentialFindings` reads a parsed workflow or composite action
// and names every place that breaks that, job and step included. The rules:
//
//  1. Only the allowed secrets are read, each by name.
//  2. No job passes `secrets: inherit`.
//  3. A `bot-push` uses the push App, with no PAT or GITHUB_TOKEN fallback.
//  4. A minted App token is narrowed to this repository and its permissions.
//  5. `GITHUB_TOKEN` is not granted a write.
//  6. NEAT-AI-core's pin sync is called only when the push App is available.
//  7. A `run:` that pushes or opens a pull request uses a minted token.
//  8. No job names an environment.

import { isBotPush, type Workflow } from "./workflow_test_utils.ts";

/** The only secrets any expression may name, compared without case. */
const ALLOWED_SECRETS = [
  "GITHUB_TOKEN",
  "CODECOV_TOKEN",
  "ACTIONS_PUSH_APP_CLIENT_ID",
  "ACTIONS_PUSH_APP_PRIVATE_KEY",
];

const CLIENT_ID = "${{ secrets.ACTIONS_PUSH_APP_CLIENT_ID }}";
const PRIVATE_KEY = "${{ secrets.ACTIONS_PUSH_APP_PRIVATE_KEY }}";
const BOTH_SECRETS_SET = "${{ secrets.ACTIONS_PUSH_APP_CLIENT_ID != '' && " +
  "secrets.ACTIONS_PUSH_APP_PRIVATE_KEY != '' }}";
const APP_TOKEN_ACTION = "actions/create-github-app-token@";
const PIN_SYNC_WORKFLOW = "stSoftwareAU/NEAT-AI-core/.github/workflows/deno-pin-sync.yml@";
const REPOSITORY = "NEAT-AI-Examples";
const TOKEN_PERMISSIONS = ["permission-contents", "permission-pull-requests"];
const FORBIDDEN_TOKEN_INPUTS = ["owner", "enterprise", "skip-token-revoke"];

type Mapping = Record<string, unknown>;

function isMapping(value: unknown): value is Mapping {
  return typeof value === "object" && value !== null && !Array.isArray(value);
}

function mapping(value: unknown): Mapping {
  return isMapping(value) ? value : {};
}

/** Is `value` the expression `expected`, whitespace aside? */
function isExpression(value: unknown, expected: string): boolean {
  return typeof value === "string" && value.replace(/\s+/g, "") === expected.replace(/\s+/g, "");
}

/** The body of every `${{ … }}` in `text`; an unclosed one is read to the end. */
function expressionsIn(text: string): string[] {
  const bodies: string[] = [];
  let start = text.indexOf("${{");
  while (start !== -1) {
    let end = start + 3;
    let quoted = false;
    for (; end < text.length; end++) {
      if (text[end] === "'") quoted = !quoted;
      else if (!quoted && text.startsWith("}}", end)) break;
    }
    bodies.push(text.slice(start + 3, end));
    start = text.indexOf("${{", end);
  }
  return bodies;
}

/** What one expression reads from the `secrets` context. */
function secretReads(expression: string): string[] {
  const tokens = (expression.match(/'[^']*'?|[A-Za-z_][A-Za-z0-9_-]*|\S/g) ?? []) as string[];
  const reads: string[] = [];
  for (let i = 0; i < tokens.length; i++) {
    // `needs.x.outputs.secrets` is a property, not the context.
    if (tokens[i].toLowerCase() !== "secrets" || tokens[i - 1] === ".") continue;
    let name: string | undefined;
    if (tokens[i + 1] === "." && /^[A-Za-z_]/.test(tokens[i + 2] ?? "")) {
      name = tokens[i + 2];
    } else if (tokens[i + 1] === "[" && tokens[i + 3] === "]") {
      name = /^'([^']+)'$/.exec(tokens[i + 2])?.[1];
    }
    if (name === undefined) reads.push("reads secrets it does not name");
    else if (!ALLOWED_SECRETS.includes(name.toUpperCase())) reads.push(`reads ${name}`);
  }
  return reads;
}

function stepsOf(container: unknown): Mapping[] {
  const steps = mapping(container).steps;
  return Array.isArray(steps) ? steps.filter(isMapping) : [];
}

function stepLabel(owner: string, step: Mapping, index: number): string {
  return `${owner} step '${String(step.name ?? step.id ?? step.uses ?? `#${index + 1}`)}'`;
}

/** Rule 1: walks every string, and reads a job's or step's bare `if:` whole. */
function secretFindings(doc: Workflow): string[] {
  const findings: string[] = [];
  const scan = (location: string, expressions: string[]) => {
    for (const read of expressions.flatMap(secretReads)) findings.push(`${location}: ${read}`);
  };
  const walk = (value: unknown, location: string) => {
    if (typeof value === "string") scan(location, expressionsIn(value));
    else if (Array.isArray(value)) value.forEach((item) => walk(item, location));
    else if (isMapping(value)) Object.values(value).forEach((item) => walk(item, location));
  };
  /** A job or a step: its `if:` is an expression with or without braces. */
  const walkConditional = (node: Mapping, location: string) => {
    for (const [key, value] of Object.entries(node)) {
      if (key === "steps") continue;
      if (key === "if" && typeof value === "string") scan(location, [value]);
      else walk(value, location);
    }
  };
  const walkSteps = (container: unknown, owner: string) => {
    stepsOf(container).forEach((step, i) => walkConditional(step, stepLabel(owner, step, i)));
  };

  for (const [key, value] of Object.entries(mapping(doc))) {
    if (key === "jobs") {
      for (const [id, job] of Object.entries(mapping(value))) {
        walkConditional(mapping(job), `job '${id}'`);
        walkSteps(job, `job '${id}'`);
      }
    } else if (key === "runs") {
      walkConditional(mapping(value), "composite");
      walkSteps(value, "composite");
    } else {
      walk(value, "workflow");
    }
  }
  return findings;
}

/** The two inputs that hand the push App's credentials to an action. */
function appInputFindings(inputs: Mapping, id: string, key: string): string[] {
  const findings: string[] = [];
  if (!isExpression(inputs[id], CLIENT_ID)) findings.push(`${id} must be ${CLIENT_ID}`);
  if (!isExpression(inputs[key], PRIVATE_KEY)) findings.push(`${key} must be ${PRIVATE_KEY}`);
  return findings;
}

/** Rules 3 and 4: the steps that push, and the steps that mint a token. */
function actionFindings(step: Mapping): string[] {
  const inputs = mapping(step.with);
  const uses = String(step.uses ?? "");
  const findings: string[] = [];
  if (isBotPush(step)) {
    if ("push-pat" in inputs) findings.push("passes push-pat");
    const fallback = inputs["allow-github-token"];
    if (fallback !== false && fallback !== "false") {
      findings.push("allow-github-token must be false");
    }
    findings.push(...appInputFindings(inputs, "app-client-id", "app-private-key"));
    return findings.map((finding) => `bot-push ${finding}`);
  }
  if (!uses.startsWith(APP_TOKEN_ACTION)) return findings;

  if (String(inputs.repositories ?? "").trim() !== REPOSITORY) {
    findings.push(`repositories must be exactly ${REPOSITORY}`);
  }
  const permissions = Object.keys(inputs).filter((name) => name.startsWith("permission-"));
  if (permissions.length === 0) {
    findings.push("names no permission-* input, so the token gets all the App has");
  }
  for (const name of permissions) {
    if (!TOKEN_PERMISSIONS.includes(name)) findings.push(`asks for ${name}`);
  }
  for (const name of FORBIDDEN_TOKEN_INPUTS) {
    if (name in inputs) findings.push(`passes ${name}`);
  }
  findings.push(...appInputFindings(inputs, "client-id", "private-key"));
  const tolerated = step["continue-on-error"];
  if (tolerated !== undefined && tolerated !== false) findings.push("sets continue-on-error");
  return findings.map((finding) => `create-github-app-token ${finding}`);
}

/**
 * The simple commands of a shell script, each as its words. Quoted text stays
 * inside its word, so prose passed to `echo` is never read as a command, while
 * `$( … )` is read as one even inside double quotes. Comments are dropped.
 */
function shellCommands(script: string): string[][] {
  const text = script.replace(/\\\r?\n/g, " ");
  const commands: string[][] = [];
  let words: string[] = [];
  let word = "";
  let quote = "";
  const substitutions: string[] = [];
  const endWord = () => {
    if (word !== "") words.push(word);
    word = "";
  };
  const endCommand = () => {
    endWord();
    if (words.length > 0) commands.push(words);
    words = [];
  };
  for (let i = 0; i < text.length; i++) {
    const char = text[i];
    if (quote === "'") {
      if (char === "'") quote = "";
      else word += char;
    } else if (char === "\\") {
      word += text[++i] ?? "";
    } else if (char === "$" && text[i + 1] === "(") {
      substitutions.push(quote);
      quote = "";
      endCommand();
      i++;
    } else if (quote === '"') {
      if (char === '"') quote = "";
      else word += char;
    } else if (char === "'" || char === '"') {
      quote = char;
    } else if (char === ")" && substitutions.length > 0) {
      endCommand();
      quote = substitutions.pop()!;
    } else if (char === "#" && word === "") {
      while (i + 1 < text.length && text[i + 1] !== "\n") i++;
    } else if ("\n;|&()".includes(char)) {
      endCommand();
    } else if (char === " " || char === "\t" || char === "\r") {
      endWord();
    } else {
      word += char;
    }
  }
  endCommand();
  return commands;
}

const SHELL_PREFIXES = new Set([
  ..."if while until then else elif do ! { time command exec env".split(" "),
]);

/** The options of each program whose value is the next word. */
const TIMEOUT_VALUE_OPTIONS = ["-k", "--kill-after", "-s", "--signal"];
const GH_VALUE_OPTIONS = ["-R", "--repo"];
const GIT_VALUE_OPTIONS = ["-c", "-C", "--git-dir", "--work-tree", "--namespace"];

/** The index, from `i`, of the first word that is no option or option's value. */
function skipOptions(words: string[], i: number, takesValue: string[]): number {
  while (i < words.length && words[i].startsWith("-")) i += takesValue.includes(words[i]) ? 2 : 1;
  return i;
}

/**
 * Does this command push, or open a pull request? A command hidden in
 * `bash -c "…"` or in a called script is not seen; rule 5, which grants
 * `GITHUB_TOKEN` no write, covers that.
 */
function isWriteCommand(words: string[]): boolean {
  let i = 0;
  while (i < words.length) {
    if (SHELL_PREFIXES.has(words[i]) || /^[A-Za-z_][A-Za-z0-9_]*=/.test(words[i])) i++;
    // `timeout` takes its options, then a duration, then the command.
    else if (words[i] === "timeout") i = skipOptions(words, i + 1, TIMEOUT_VALUE_OPTIONS) + 1;
    else break;
  }
  const program = words[i]?.split("/").at(-1);
  if (program === "gh") {
    const group = skipOptions(words, i + 1, GH_VALUE_OPTIONS);
    const verb = skipOptions(words, group + 1, GH_VALUE_OPTIONS);
    return words[group] === "pr" && words[verb] === "create";
  }
  if (program !== "git" && program !== "git_c") return false;
  return words[skipOptions(words, i + 1, GIT_VALUE_OPTIONS)] === "push";
}

/** Rule 7: a `run:` that writes must use a token minted earlier in its job. */
function writeTokenFindings(steps: Mapping[], owner: string): string[] {
  const findings: string[] = [];
  const minted: string[] = [];
  steps.forEach((step, i) => {
    if (typeof step.run === "string" && shellCommands(step.run).some(isWriteCommand)) {
      const token = mapping(step.env).GH_TOKEN;
      if (!minted.some((id) => isExpression(token, `\${{ steps.${id}.outputs.token }}`))) {
        findings.push(
          `${stepLabel(owner, step, i)}: writes without GH_TOKEN from an earlier ` +
            "create-github-app-token step",
        );
      }
    }
    if (String(step.uses ?? "").startsWith(APP_TOKEN_ACTION) && typeof step.id === "string") {
      minted.push(step.id);
    }
  });
  return findings;
}

/**
 * Rule 5: what a job's `GITHUB_TOKEN` may do. The job calling NEAT-AI-core's
 * pin-sync workflow may grant `contents: write`, which that workflow asks for,
 * and nothing else this rule names.
 */
function permissionFindings(permissions: unknown): string[] {
  if (permissions === undefined || permissions === null) {
    return ["has no permissions block, so GITHUB_TOKEN gets the repository default"];
  }
  if (permissions === "write-all") return ["grants GITHUB_TOKEN write-all"];
  return ["contents", "pull-requests"]
    .filter((scope) => mapping(permissions)[scope] === "write")
    .map((scope) => `grants GITHUB_TOKEN ${scope}: write`);
}

/** The gate's `available` output must say whether both App secrets are set. */
function gateFindings(id: string, gate: Mapping): string[] {
  const output = String(mapping(gate.outputs).available ?? "").replace(/\s+/g, "");
  const source = /^\$\{\{steps\.([A-Za-z0-9_-]+)\.outputs\.available\}\}$/.exec(output)?.[1];
  if (source === undefined) {
    return [`gate job '${id}' must take its available output from a step's available output`];
  }
  const step = stepsOf(gate).find((candidate) => candidate.id === source);
  if (!isExpression(mapping(step?.env).AVAILABLE, BOTH_SECRETS_SET)) {
    return [`gate job '${id}' step '${source}' must set env AVAILABLE to ${BOTH_SECRETS_SET}`];
  }
  return [];
}

/** Rule 6: the pinned core workflow falls back to GITHUB_TOKEN without the App. */
function pinSyncFindings(job: Mapping, jobs: Mapping): string[] {
  const findings: string[] = [];
  const condition = String(job.if ?? "").trim().replace(/^\$\{\{/, "").replace(/\}\}$/, "").trim();
  const gate = /^needs\.([A-Za-z0-9_-]+)\.outputs\.available\s*==\s*'true'$/.exec(condition)?.[1];
  const needs = [job.needs ?? []].flat().map(String);
  if (gate === undefined || !needs.includes(gate)) {
    findings.push("must be gated on needs.<job>.outputs.available == 'true'");
  } else {
    findings.push(...gateFindings(gate, mapping(jobs[gate])));
  }
  const secrets = mapping(job.secrets);
  if (
    Object.keys(secrets).length !== 2 ||
    !isExpression(secrets.ACTIONS_PUSH_APP_CLIENT_ID, CLIENT_ID) ||
    !isExpression(secrets.ACTIONS_PUSH_APP_PRIVATE_KEY, PRIVATE_KEY)
  ) {
    findings.push("must pass exactly the two push App secrets");
  }
  return findings;
}

/** Every breach of the credential policy in a workflow or composite action. */
export function credentialFindings(doc: Workflow): string[] {
  const findings = secretFindings(doc);
  const checkSteps = (container: unknown, owner: string) => {
    const steps = stepsOf(container);
    steps.forEach((step, i) => {
      for (const finding of actionFindings(step)) {
        findings.push(`${stepLabel(owner, step, i)}: ${finding}`);
      }
    });
    findings.push(...writeTokenFindings(steps, owner));
  };

  for (const [id, raw] of Object.entries(mapping(mapping(doc).jobs))) {
    const job = mapping(raw);
    const owner = `job '${id}'`;
    const add = (finding: string) => findings.push(`${owner}: ${finding}`);
    // Rule 2.
    if (job.secrets === "inherit") add("passes secrets: inherit");
    const pinSync = String(job.uses ?? "").startsWith(PIN_SYNC_WORKFLOW);
    if (pinSync) pinSyncFindings(job, mapping(mapping(doc).jobs)).forEach(add);
    permissionFindings(job.permissions ?? mapping(doc).permissions)
      .filter((finding) => !(pinSync && finding === "grants GITHUB_TOKEN contents: write"))
      .forEach(add);
    // Rule 8.
    if (job.environment !== undefined) {
      add("names an environment, which can wait for manual approval");
    }
    checkSteps(job, owner);
  }
  checkSteps(mapping(doc).runs, "composite");
  return findings;
}
