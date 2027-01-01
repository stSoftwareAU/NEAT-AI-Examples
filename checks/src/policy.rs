//! The rules that every workflow keeps. Each function returns what breaks its
//! rule, so an empty list means that the rule is kept.

use crate::workflow::{Step, all_steps, checkouts, entries, list, steps_of, texts};
use regex::Regex;
use yaml_rust2::Yaml;

/// The script that checks a download against the digest it is given.
pub const INSTALLER: &str = ".github/scripts/install_verified_tool.sh";

/// The first line of every script that has more than one line.
pub const STRICT_MODE: &str = "set -euo pipefail";

/// The job that says whether a pull request changes more than documents.
pub const CHANGES: &str = "changes";

/// The workflow that holds that job.
pub const DETECT_CHANGES: &str = "./.github/workflows/detect-changes.yml";

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).expect("a pattern that can be read")
}

fn places<'a>(steps: impl IntoIterator<Item = Step<'a>>) -> Vec<String> {
    steps.into_iter().map(|step| step.place).collect()
}

/// Every action and every reusable workflow that is not pinned to a commit. A
/// tag or a branch can be moved to other code; a commit can't. What is in this
/// repository (`./…`) needs no pin.
pub fn unpinned(document: &Yaml) -> Vec<String> {
    let jobs = entries(&document["jobs"]).into_iter();
    let called = jobs.map(|(id, job)| {
        let uses = job["uses"].as_str().unwrap_or_default();
        (format!("job '{id}'"), uses.to_owned())
    });
    let commit = regex(r"@[0-9a-f]{40}$");
    called
        .chain(all_steps(document).into_iter().map(|step| {
            let uses = step.uses().to_owned();
            (step.place, uses)
        }))
        .filter(|(_, uses)| !uses.is_empty() && !uses.starts_with("./") && !commit.is_match(uses))
        .map(|(place, uses)| format!("{place} uses {uses}"))
        .collect()
}

/// Scripts of more than one line that do not open with [`STRICT_MODE`]. The
/// runner only starts Bash with `-e`, so an unset variable or a failure in the
/// middle of a pipe would go unseen.
pub fn without_strict_mode(document: &Yaml) -> Vec<String> {
    places(all_steps(document).into_iter().filter(|step| {
        let shell = step.yaml["shell"].as_str().unwrap_or("bash");
        let is_shell = shell.starts_with("bash") || shell.starts_with("sh");
        let mut lines = step.run().trim_end().lines();
        let first = lines.next().unwrap_or_default();
        is_shell && lines.next().is_some() && first.trim() != STRICT_MODE
    }))
}

/// Downloads that do not go through [`INSTALLER`] with a digest in the step. A
/// release can be replaced under the same version number. What goes straight to
/// `jq` is data to read, not a program.
pub fn unverified_downloads(document: &Yaml) -> Vec<String> {
    let (download, digest) = (regex(r"\b(curl|wget)\b"), regex(r"\b[0-9a-f]{64}\b"));
    let read = regex(r"\bcurl\b[^|;&\n]*\|\s*jq\b");
    places(all_steps(document).into_iter().filter(|step| {
        let run = step.run();
        let verified = run.contains(INSTALLER) && digest.is_match(run);
        !verified && download.is_match(&read.replace_all(run, ""))
    }))
}

/// Uses of npm that let a package run its own scripts while it is installed.
pub fn npm_with_scripts(document: &Yaml) -> Vec<String> {
    let install = regex(r"(^|[;&|(\s])(npm\s+(install|i|add|ci|exec)\b|npx\b)");
    places(all_steps(document).into_iter().filter(|step| {
        let commands = step.run().replace("\\\n", " ");
        commands
            .lines()
            .any(|line| install.is_match(line) && !line.contains("--ignore-scripts"))
    }))
}

/// Checkouts that leave the run's token in `.git/config`, where every later
/// step can read it.
pub fn kept_credentials(document: &Yaml) -> Vec<String> {
    let steps = checkouts(all_steps(document)).into_iter();
    places(steps.filter(|step| step.yaml["with"]["persist-credentials"] != Yaml::Boolean(false)))
}

/// Scripts with an expression in them. Its value becomes part of the script, so
/// whoever chose the value can run commands. It belongs in `env:`.
pub fn expressions_in_scripts(document: &Yaml) -> Vec<String> {
    let steps = all_steps(document).into_iter();
    places(steps.filter(|step| step.run().contains("${{")))
}

/// True when a step runs code that a pull request can change.
pub fn runs_pull_request_code(step: &Step) -> bool {
    let run = step.run();
    step.uses().starts_with("./")
        || ["cargo ", "quality.sh"]
            .iter()
            .any(|command| run.contains(command))
}

/// True when a step is given a secret.
pub fn has_secret(step: &Step) -> bool {
    texts(step.yaml)
        .iter()
        .any(|text| text.contains("secrets."))
}

/// Jobs that run a pull request's code and also hold a secret. That code can
/// change what a later step runs, through `$GITHUB_PATH`, and read the secret.
pub fn secrets_beside_code(document: &Yaml) -> Vec<String> {
    let exposed = |job: &Yaml| {
        let steps = steps_of(job);
        steps.iter().any(runs_pull_request_code) && steps.iter().any(has_secret)
    };
    let jobs = entries(&document["jobs"]).into_iter();
    jobs.filter(|(_, job)| exposed(job))
        .map(|(id, _)| format!("job '{id}'"))
        .collect()
}

/// What breaks the agreement with the [`CHANGES`] job: a job that waits for it
/// is left out only when its answer is exactly `false`. Without an answer, as
/// when that job fails, the work runs.
pub fn unsafe_gates(document: &Yaml) -> Vec<String> {
    let jobs = &document["jobs"];
    let gated = entries(jobs).into_iter();
    let gated: Vec<_> = gated
        .filter(|(_, job)| list(&job["needs"]).contains(&CHANGES))
        .collect();
    if gated.is_empty() {
        return Vec::new();
    }
    let mut found = Vec::new();
    if jobs[CHANGES]["uses"].as_str() != Some(DETECT_CHANGES) {
        found.push(format!("job '{CHANGES}' does not call {DETECT_CHANGES}"));
    }
    let answer = regex(r"needs\.changes\.outputs\.([A-Za-z0-9_-]+)");
    for (id, job) in gated {
        let condition = job["if"].as_str().unwrap_or_default();
        if !condition.contains("!cancelled()") && !condition.contains("always()") {
            found.push(format!("job '{id}' is left out when '{CHANGES}' fails"));
        }
        let mut conditions = vec![condition];
        conditions.extend(
            steps_of(job)
                .iter()
                .filter_map(|step| step.yaml["if"].as_str()),
        );
        for text in texts(job) {
            for part in answer.captures_iter(text) {
                let all = part.get(0).expect("the whole match");
                if &part[1] != "changed" {
                    found.push(format!("job '{id}' reads {}, which is not there", &part[0]));
                }
                let (before, after) = (&text[..all.start()], &text[all.end()..]);
                let (before, after) = (before.trim_end(), after.trim_start());
                let reversed = before.ends_with("==") || before.ends_with("!=");
                let compared = after.starts_with("==") || after.starts_with("!=");
                let asks_for_false = after
                    .strip_prefix("!=")
                    .is_some_and(|rest| rest.trim_start().starts_with("'false'"));
                let bare = !reversed && !compared;
                if reversed || compared && !asks_for_false || bare && conditions.contains(&text) {
                    found.push(format!("job '{id}' must test {} != 'false'", &part[0]));
                }
            }
        }
    }
    found
}

/// What is wrong with the workflow that holds the [`CHANGES`] job.
pub fn wrong_detection(document: &Yaml) -> Vec<&'static str> {
    let call = &document["on"]["workflow_call"];
    let steps = all_steps(document);
    let action = "./.github/actions/detect-changes";
    let detect = steps.iter().find(|step| step.uses() == action);
    let mode = detect.and_then(|step| step.yaml["with"]["mode"].as_str());
    let depth = |step: &Step| step.yaml["with"]["fetch-depth"].as_i64();
    let rules = [
        (
            call["inputs"]["mode"]["required"].as_bool() == Some(true),
            "it must ask for a mode",
        ),
        (
            !call["outputs"]["changed"].is_badvalue(),
            "it must give the output 'changed'",
        ),
        (
            document["concurrency"].is_badvalue(),
            "a concurrency group would cancel the workflow that calls it",
        ),
        (
            mode == Some("${{ inputs.mode }}"),
            "it must give the caller's mode to the detect-changes action",
        ),
        (
            checkouts(all_steps(document))
                .iter()
                .any(|step| depth(step) == Some(2)),
            "it must check out two commits, to have something to compare",
        ),
    ];
    let broken = rules.into_iter().filter(|(kept, _)| !kept);
    broken.map(|(_, rule)| rule).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::workflow::parse;

    /// A workflow with one job, `lint`, and these steps.
    fn with_steps(steps: &str) -> Yaml {
        parse(&format!("jobs:\n  lint:\n    steps:\n{steps}"))
    }

    const EMPTY: [&str; 2] = ["{}", "jobs: { empty: {} }"];

    #[test]
    fn a_document_without_steps_breaks_no_rule() {
        for text in EMPTY {
            let document = parse(text);
            for rule in [
                unpinned,
                without_strict_mode,
                unverified_downloads,
                npm_with_scripts,
                kept_credentials,
                expressions_in_scripts,
                secrets_beside_code,
                unsafe_gates,
            ] {
                assert!(rule(&document).is_empty(), "{text}");
            }
        }
    }

    #[test]
    fn a_tag_a_branch_and_a_short_commit_are_not_pins() {
        let commit = "a".repeat(40);
        let found = unpinned(&with_steps(&format!(
            "
      - {{ name: Pinned, uses: some/action@{commit} }}
      - {{ name: Tag, uses: some/action@v2 }}
      - {{ uses: some/action@main }}
      - {{ name: Short, uses: some/action@abc1234 }}
      - {{ name: Ours, uses: ./.github/actions/detect-changes }}
      - {{ name: Script, run: cargo test }}
"
        )));
        let expected = [
            "job 'lint' step 'Tag' uses some/action@v2",
            "job 'lint' step 'some/action@main' uses some/action@main",
            "job 'lint' step 'Short' uses some/action@abc1234",
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn a_reusable_workflow_and_a_composite_action_need_pins_too() {
        let commit = "a".repeat(40);
        let found = unpinned(&parse(&format!(
            "
jobs:
  moving: {{ uses: some/repo/.github/workflows/a.yml@Develop }}
  pinned: {{ uses: some/repo/.github/workflows/a.yml@{commit} }}
runs:
  steps: [{{ name: Setup, uses: some/action@v2 }}]
"
        )));
        let expected = [
            "job 'moving' uses some/repo/.github/workflows/a.yml@Develop",
            "composite step 'Setup' uses some/action@v2",
        ];
        assert_eq!(found, expected);
    }

    #[test]
    fn a_long_script_must_open_with_strict_mode() {
        let found = without_strict_mode(&with_steps(
            "
      - { name: Strict, run: \"set -euo pipefail\\ncargo test\\n\\n\" }
      - { name: No set, run: \"cargo build\\ncargo test\" }
      - { name: No -e, shell: bash, run: \"set -uo pipefail\\ncargo test\" }
      - { name: Only -e, shell: bash, run: \"set -e\\ncargo test\" }
      - { name: One line, run: \"cargo test\\n\" }
      - { name: PowerShell, shell: pwsh, run: \"Write-Host a\\nWrite-Host b\" }
      - { name: Python, shell: python, run: \"import sys\\nprint(sys.version)\" }
",
        ));
        let expected =
            ["No set", "No -e", "Only -e"].map(|name| format!("job 'lint' step '{name}'"));
        assert_eq!(found, expected);
    }

    #[test]
    fn a_download_needs_the_installer_and_a_digest() {
        let digest = "a".repeat(64);
        let found = unverified_downloads(&with_steps(&format!(
            "
      - {{ name: By hand, run: curl -sSfL https://example.test/tool.tar.gz -o t.tgz }}
      - {{ name: Wget, run: wget https://example.test/tool.tar.gz }}
      - {{ name: No digest, run: \"curl https://example.test/sums -o s; {INSTALLER} x $(cat s) tool\" }}
      - {{ name: Digest, run: \"{INSTALLER} https://example.test/curl {digest} tool\" }}
      - {{ name: No download, run: cargo test }}
      - {{ name: Data, run: \"curl https://example.test/list |\\n  jq .name\" }}
      - {{ name: Both, run: \"curl https://example.test/list | jq .name; curl https://example.test/a -o a\" }}
"
        )));
        let expected = ["By hand", "Wget", "No digest", "Both"]
            .map(|name| format!("job 'lint' step '{name}'"));
        assert_eq!(found, expected);
    }

    #[test]
    fn npm_may_not_run_the_scripts_of_a_package() {
        let found = npm_with_scripts(&with_steps(
            "
      - { name: install, run: npm install -g some-linter@1.2.3 }
      - { name: ci, run: npm ci }
      - { name: i, run: npm i -g tool@1.0.0 }
      - { name: add, run: npm add tool@1.0.0 }
      - { name: npx, run: npx tool@1.0.0 --check }
      - { name: second, run: \"npm ci --ignore-scripts\\nnpm install -g tool@2.0.0\" }
      - { name: guarded, run: \"npm install -g \\\\\\n  --ignore-scripts \\\\\\n  tool@1.2.3\" }
      - { name: other, run: cargo test }
",
        ));
        let expected = ["install", "ci", "i", "add", "npx", "second"]
            .map(|name| format!("job 'lint' step '{name}'"));
        assert_eq!(found, expected);
    }

    #[test]
    fn a_checkout_may_not_keep_the_token() {
        let found = kept_credentials(&with_steps(
            "
      - { name: Clean, uses: actions/checkout@v6, with: { persist-credentials: false } }
      - { name: Default, uses: actions/checkout@v6 }
      - { name: Kept, uses: actions/checkout@v6, with: { persist-credentials: true } }
      - { name: Fetch, run: git fetch origin }
",
        ));
        let expected = ["Default", "Kept"].map(|name| format!("job 'lint' step '{name}'"));
        assert_eq!(found, expected);
    }

    #[test]
    fn a_script_takes_values_from_its_environment() {
        let found = expressions_in_scripts(&with_steps(
            "
      - { name: Inside, run: \"echo ${{ github.head_ref }}\" }
      - { name: Through env, env: { REF: \"${{ github.head_ref }}\" }, run: echo \"$REF\" }
",
        ));
        assert_eq!(found, ["job 'lint' step 'Inside'"]);
    }

    #[test]
    fn a_secret_stays_away_from_a_pull_requests_code() {
        let document = parse(
            "
jobs:
  together:
    steps:
      - run: cargo test
      - { uses: some/upload@v1, with: { token: \"${{ secrets.TOKEN }}\" } }
  local:
    steps:
      - { uses: ./.github/actions/detect-changes, env: { T: \"${{ secrets.TOKEN }}\" } }
  code: { steps: [{ run: cargo test }] }
  secret: { steps: [{ run: upload, env: { T: \"${{ secrets.TOKEN }}\" } }] }
",
        );
        let expected = ["job 'together'", "job 'local'"];
        assert_eq!(secrets_beside_code(&document), expected);
    }

    /// A workflow whose job `scan` waits for `changes`, with this condition.
    fn gated(condition: &str, steps: &str) -> Yaml {
        parse(&format!(
            "
jobs:
  scan:
    needs: changes
    if: \"{condition}\"
    steps: [{steps}]
  changes: {{ uses: {DETECT_CHANGES}, with: {{ mode: code }} }}
"
        ))
    }

    const SAFE: &str = "!cancelled() && needs.changes.outputs.changed != 'false'";

    #[test]
    fn a_gate_that_asks_for_exactly_false_is_safe() {
        assert!(unsafe_gates(&gated(SAFE, "")).is_empty());
        let reads = "{ env: { CHANGED: \"${{ needs.changes.outputs.changed }}\" }, run: 'true' }";
        assert!(unsafe_gates(&gated("${{ always() }}", reads)).is_empty());
    }

    #[test]
    fn a_gate_must_run_its_job_when_there_is_no_answer() {
        let test = "job 'scan' must test needs.changes.outputs.changed != 'false'";
        for condition in [
            "!cancelled() && needs.changes.outputs.changed == 'true'",
            "!cancelled() && needs.changes.outputs.changed != ''",
            "!cancelled() && 'false' != needs.changes.outputs.changed",
            "!cancelled() && needs.changes.outputs.changed",
            "!cancelled() && contains(needs.changes.outputs.changed, 'true')",
        ] {
            assert_eq!(unsafe_gates(&gated(condition, "")), [test], "{condition}");
            let step = format!("{{ if: \"{condition}\", run: cargo test }}");
            assert_eq!(unsafe_gates(&gated(SAFE, &step)), [test], "{condition}");
        }
    }

    #[test]
    fn a_gate_must_survive_a_failed_changes_job() {
        let left_out = ["job 'scan' is left out when 'changes' fails"];
        for condition in ["needs.changes.outputs.changed != 'false'", ""] {
            assert_eq!(unsafe_gates(&gated(condition, "")), left_out);
        }
    }

    #[test]
    fn a_gate_must_read_an_output_that_is_there() {
        let document = gated(
            "!cancelled() && needs.changes.outputs.chnaged != 'false'",
            "",
        );
        let expected = ["job 'scan' reads needs.changes.outputs.chnaged, which is not there"];
        assert_eq!(unsafe_gates(&document), expected);
    }

    #[test]
    fn a_gate_needs_the_shared_changes_job() {
        let condition = format!("needs: changes, if: \"{SAFE}\"");
        let own = "changes: { steps: [{ run: echo changed=false }] }";
        for changes in ["", own] {
            let text = format!("jobs:\n  scan: {{ {condition} }}\n  {changes}");
            let expected = [format!("job 'changes' does not call {DETECT_CHANGES}")];
            assert_eq!(unsafe_gates(&parse(&text)), expected);
        }
    }

    #[test]
    fn every_fault_in_the_detection_is_found() {
        let found = wrong_detection(&parse(
            "
on: { workflow_call: {} }
concurrency: { group: one }
jobs:
  detect:
    steps:
      - { uses: actions/checkout@v6, with: { fetch-depth: 1 } }
      - { run: echo changed=false }
",
        ));
        assert_eq!(found.len(), 5, "{found:?}");
    }
}
