//! Checks on the workflows and composite actions of this repository.

use neat_ai_examples_checks::policy::{self, CHANGES, DETECT_CHANGES, INSTALLER};
use neat_ai_examples_checks::workflow::{
    Document, Step, all_steps, checkouts, documents, entries, list, steps_of, workflow,
    workflow_names,
};
use regex::Regex;
use yaml_rust2::Yaml;

/// The required checks that are left out of a pull request that changes
/// nothing they look at.
const GATED: [&str; 6] = [
    "actionlint.yml",
    "dependency-review.yml",
    "markdown-lint.yml",
    "quality.yml",
    "semgrep.yml",
    "shellcheck.yml",
];

/// The workflows that check every pull request, whatever its base branch.
const PULL_REQUEST_CHECKS: [&str; 7] = [
    "actionlint.yml",
    "dependency-review.yml",
    "gitleaks.yml",
    "markdown-lint.yml",
    "quality.yml",
    "semgrep.yml",
    "shellcheck.yml",
];

/// What breaks `rule` in any workflow or composite action.
fn broken(rule: impl Fn(&Yaml) -> Vec<String>) -> Vec<String> {
    let found = documents().into_iter().flat_map(|Document { path, yaml }| {
        let found = rule(&yaml).into_iter();
        found
            .map(|fault| format!("{path}: {fault}"))
            .collect::<Vec<_>>()
    });
    found.collect()
}

/// Fails with one line for each fault.
fn assert_none(faults: &[String], rule: &str) {
    assert!(faults.is_empty(), "{rule}:\n{}", faults.join("\n"));
}

#[test]
fn every_action_is_pinned_to_a_commit() {
    assert_none(
        &broken(policy::unpinned),
        "pin each to a 40-character commit",
    );
}

#[test]
fn every_long_script_opens_with_strict_mode() {
    let faults = broken(policy::without_strict_mode);
    assert_none(&faults, "open each with 'set -euo pipefail'");
}

#[test]
fn every_download_is_checked_against_a_digest() {
    let faults = broken(policy::unverified_downloads);
    assert_none(&faults, "download through the installer, with a digest");
}

#[test]
fn no_npm_package_runs_its_own_scripts() {
    assert_none(&broken(policy::npm_with_scripts), "add --ignore-scripts");
}

#[test]
fn no_checkout_keeps_the_token() {
    let faults = broken(policy::kept_credentials);
    assert_none(&faults, "set persist-credentials: false");
}

#[test]
fn no_script_holds_an_expression() {
    let faults = broken(policy::expressions_in_scripts);
    assert_none(&faults, "give the value to the script through env:");
}

#[test]
fn no_secret_is_beside_a_pull_requests_code() {
    let for_pull_requests = |document: &Yaml| {
        if document["on"]["pull_request"].is_badvalue() {
            return Vec::new();
        }
        policy::secrets_beside_code(document)
    };
    assert_none(
        &broken(for_pull_requests),
        "give the secret's step a job of its own",
    );
}

#[test]
fn every_gate_runs_its_job_unless_the_answer_is_false() {
    assert_none(
        &broken(policy::unsafe_gates),
        "a gate could leave out a check",
    );
    assert!(policy::wrong_detection(&workflow("detect-changes.yml")).is_empty());
}

#[test]
fn the_required_checks_are_gated_and_only_one_asks_about_markdown() {
    for name in GATED {
        let jobs = &workflow(name)["jobs"];
        let waits = |(_, job): &(&str, &Yaml)| list(&job["needs"]).contains(&CHANGES);
        assert!(entries(jobs).iter().any(waits), "{name} has no gate");
        let changes = &jobs[CHANGES];
        assert_eq!(changes["uses"].as_str(), Some(DETECT_CHANGES), "{name}");
        let mode = if name == "markdown-lint.yml" {
            "markdown"
        } else {
            "code"
        };
        assert_eq!(changes["with"]["mode"].as_str(), Some(mode), "{name}");
    }
}

#[test]
fn a_check_runs_for_every_pull_request_and_not_again_on_develop() {
    for name in PULL_REQUEST_CHECKS {
        let on = &workflow(name)["on"];
        assert_eq!(list(&on["pull_request"]["branches"]), ["**"], "{name}");
        assert!(
            on["push"].is_badvalue(),
            "{name}: a push needs no second run"
        );
    }
}

#[test]
fn a_check_started_by_hand_asks_for_the_branch() {
    for name in PULL_REQUEST_CHECKS {
        let input = &workflow(name)["on"]["workflow_dispatch"]["inputs"]["pr_head_ref"];
        assert_eq!(input["required"].as_bool(), Some(true), "{name}");
    }
}

#[test]
fn a_newer_run_of_a_check_replaces_the_older_one() {
    for name in PULL_REQUEST_CHECKS {
        let concurrency = &workflow(name)["concurrency"];
        let group = "${{ github.workflow }}-${{ github.ref }}";
        assert_eq!(concurrency["group"].as_str(), Some(group), "{name}");
        let cancels = concurrency["cancel-in-progress"].as_bool();
        assert_eq!(cancels, Some(true), "{name}");
    }
}

#[test]
fn a_check_can_only_read_and_runs_on_a_plain_runner() {
    for name in PULL_REQUEST_CHECKS {
        let document = workflow(name);
        let rights = entries(&document["permissions"]);
        assert!(!rights.is_empty(), "{name} does not say what it may do");
        for (what, right) in rights {
            assert_eq!(right.as_str(), Some("read"), "{name}: {what}");
        }
        for (id, job) in entries(&document["jobs"]) {
            assert!(job["permissions"].is_badvalue(), "{name}: job '{id}'");
            if job["uses"].is_badvalue() {
                assert_eq!(job["runs-on"].as_str(), Some("ubuntu-latest"), "{name}");
                assert!(job["container"].is_badvalue(), "{name}: job '{id}'");
            }
        }
    }
}

#[test]
fn every_job_has_a_time_limit() {
    for name in workflow_names() {
        let document = workflow(&name);
        for (id, job) in entries(&document["jobs"]) {
            let limit = job["timeout-minutes"].as_i64();
            let called = !job["uses"].is_badvalue();
            assert!(
                called || limit.is_some_and(|limit| limit > 0),
                "{name}: job '{id}'"
            );
        }
    }
}

/// The steps of a workflow that call one of NEAT-AI-core's actions.
fn core_steps<'a>(document: &'a Yaml, action: &str) -> Vec<Step<'a>> {
    let action = format!("stSoftwareAU/NEAT-AI-core/.github/actions/{action}@");
    let steps = all_steps(document).into_iter();
    steps
        .filter(|step| step.uses().starts_with(&action))
        .collect()
}

#[test]
fn cores_actions_check_the_branch_that_the_workflow_checked_out() {
    for (name, action) in [
        ("gitleaks.yml", "gitleaks"),
        ("markdown-lint.yml", "markdown-lint"),
        ("semgrep.yml", "semgrep"),
    ] {
        let document = workflow(name);
        let own = checkouts(all_steps(&document));
        assert_eq!(own.len(), 1, "{name}");
        let branch = Some("${{ inputs.pr_head_ref || github.ref }}");
        assert_eq!(own[0].yaml["with"]["ref"].as_str(), branch, "{name}");
        let steps = core_steps(&document, action);
        assert_eq!(steps.len(), 1, "{name} must call core's {action} once");
        let second = steps[0].yaml["with"]["checkout"].as_str();
        assert_eq!(second, Some("false"), "{name}");
    }
}

#[test]
fn the_secret_scan_reads_every_commit_of_the_pull_request() {
    let document = workflow("gitleaks.yml");
    let base = core_steps(&document, "gitleaks")[0].yaml["with"]["base"].as_str();
    let expected = "origin/${{ steps.pr.outputs.base_ref || github.base_ref }}";
    assert_eq!(base, Some(expected));
    let depth = checkouts(all_steps(&document))[0].yaml["with"]["fetch-depth"].as_i64();
    assert_eq!(depth, Some(0));
}

#[test]
fn semgrep_has_no_token() {
    // With a token, Semgrep refuses the rules that the shared action gives it.
    let text = neat_ai_examples_checks::read(".github/workflows/semgrep.yml");
    let used = Regex::new(r"(?m)^[^#]*SEMGREP_APP_TOKEN").unwrap();
    assert!(!used.is_match(&text));
}

#[test]
fn actionlint_is_installed_with_a_digest_and_then_run() {
    let document = workflow("actionlint.yml");
    let steps = all_steps(&document);
    let installs = steps.iter().filter(|step| step.run().contains(INSTALLER));
    assert_eq!(installs.count(), 1);
    assert!(
        steps
            .iter()
            .any(|step| step.run().starts_with("./actionlint"))
    );
}

#[test]
fn shellcheck_comes_from_the_runner() {
    // The actions that wrap it are no longer looked after (#751).
    let document = workflow("shellcheck.yml");
    let wraps = |step: &Step| step.uses().contains("shellcheck");
    assert!(!all_steps(&document).iter().any(wraps));
    let syntax = |step: &Step| step.run().contains("quality/bash_syntax.sh");
    assert!(all_steps(&document).iter().any(syntax));
}

#[test]
fn the_quality_gate_waits_for_every_other_job() {
    let document = workflow("quality.yml");
    let jobs = entries(&document["jobs"]);
    let gate = &document["jobs"]["quality"];
    // The branch rules ask for this name.
    assert_eq!(gate["name"].as_str(), Some("Run quality checks"));
    assert_eq!(gate["if"].as_str(), Some("${{ always() }}"));
    let minutes = gate["timeout-minutes"].as_i64().unwrap();
    assert!(minutes <= 15, "it only compares results");
    let needs = list(&gate["needs"]);
    let script = steps_of(gate)[0].run();
    for (id, _) in &jobs {
        if *id == "quality" {
            continue;
        }
        assert!(needs.contains(id), "the gate does not wait for '{id}'");
        let result = format!("{}_RESULT", id.to_uppercase().replace('-', "_"));
        assert!(script.contains(&result), "the gate does not look at '{id}'");
    }
}

#[test]
fn the_examples_wait_only_for_the_changes_job() {
    let document = workflow("quality.yml");
    let job = &document["jobs"]["rust-examples"];
    assert_eq!(list(&job["needs"]), [CHANGES]);
}

#[test]
fn the_checks_on_this_repository_wait_for_nothing() {
    // They read the documents, so they also run for a change to those alone.
    let document = workflow("quality.yml");
    let job = &document["jobs"]["repository-checks"];
    assert!(job["needs"].is_badvalue());
    let runs = |step: &Step| step.run().contains("cargo test") && step.run().contains("checks");
    assert!(steps_of(job).iter().any(runs));
}

#[test]
fn cargo_builds_the_branch_that_the_run_started_on_without_a_cache() {
    // A run that someone starts on Develop must not build another branch's
    // code: that code could fill a cache which Develop then reads (#921).
    let document = workflow("quality.yml");
    for (id, job) in entries(&document["jobs"]) {
        let steps = steps_of(job);
        if !steps.iter().any(|step| step.run().contains("cargo ")) {
            continue;
        }
        assert!(
            !steps.iter().any(|step| step.uses().contains("cache")),
            "{id}"
        );
        for step in checkouts(steps) {
            assert!(step.yaml["with"]["ref"].is_badvalue(), "{id}");
        }
    }
}

#[test]
fn the_locked_crates_are_audited_every_week_and_for_every_pull_request() {
    let document = workflow("cargo-audit.yml");
    let on = &document["on"];
    assert!(on["schedule"][0]["cron"].as_str().is_some());
    assert_eq!(list(&on["pull_request"]["branches"]), ["**"]);
    let audits = |step: &Step| step.run() == "cargo audit";
    assert!(all_steps(&document).iter().any(audits));
}

#[test]
fn the_weekly_update_moves_neat_ai_and_holds_back_what_is_new_on_crates_io() {
    let document = workflow("cargo-upgrade.yml");
    assert!(document["on"]["schedule"][0]["cron"].as_str().is_some());
    let script: String = all_steps(&document).iter().map(|step| step.run()).collect();
    let moves = script.find("./scripts/family-pins.sh\n").expect("NEAT-AI");
    let updates = script.find("cargo update\n").expect("the other crates");
    let holds = script.find("./scripts/family-pins.sh --hold-fresh ");
    let holds = holds.expect("the 24 hours");
    assert!(moves < updates && updates < holds);
}

#[test]
fn no_workflow_needs_deno() {
    // The branch rules still ask for this job's old name.
    let old_name = "former-required-check.yml";
    for Document { path, .. } in documents() {
        let text = neat_ai_examples_checks::read(&path).to_lowercase();
        assert!(!text.contains("deno") || path.ends_with(old_name), "{path}");
    }
}
