//! Checks on the files that every contributor relies on.

use neat_ai_examples_checks::{read, root};
use regex::Regex;
use std::collections::BTreeSet;
use std::fs;
use std::process::Command;
use tempfile::TempDir;

/// Which of these paths Git leaves out, under this repository's `.gitignore`.
fn ignored(paths: &[&str]) -> BTreeSet<String> {
    let folder = TempDir::new().unwrap();
    fs::write(folder.path().join(".gitignore"), read(".gitignore")).unwrap();
    let git = |arguments: &[&str]| {
        let mut command = Command::new("git");
        command.arg("-C").arg(folder.path()).args(arguments);
        command.output().expect("Git starts")
    };
    assert!(git(&["init", "-q"]).status.success());
    let mut arguments = vec!["check-ignore", "--no-index", "--"];
    arguments.extend(paths);
    let out = String::from_utf8(git(&arguments).stdout).unwrap();
    out.lines().map(str::to_owned).collect()
}

#[test]
fn git_leaves_out_files_that_hold_credentials() {
    let secret = [
        "config.json",
        "credentials.json",
        "secrets.json",
        "service-account.json",
        "server.pem",
        "private.key",
        "id_rsa",
        "id_rsa.pub",
        "examples/config.json",
        "deep/nested/service-account.json",
        "deep/nested/server.pem",
        "deep/nested/id_rsa",
    ];
    let ignored = ignored(&secret);
    for path in secret {
        assert!(ignored.contains(path), "{path} could be committed (#422)");
    }
}

#[test]
fn git_keeps_the_files_of_this_repository() {
    let kept = [
        "README.md",
        "Cargo.toml",
        "quality.sh",
        "common/run_chart.rs",
    ];
    assert!(ignored(&kept).is_empty());
}

#[test]
fn a_change_to_what_ci_runs_needs_an_owners_review() {
    let text = read(".github/CODEOWNERS");
    let lines = text.lines().map(str::trim);
    let rules: Vec<_> = lines
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .collect();
    let team = Regex::new(r"\s@[A-Za-z0-9-]+/[A-Za-z0-9-]+").unwrap();
    for rule in &rules {
        assert!(team.is_match(rule), "no team owns: {rule}");
    }
    let paths = rules
        .iter()
        .filter_map(|rule| rule.split_whitespace().next());
    let paths: BTreeSet<_> = paths.collect();
    for path in [
        "/.github/workflows/",
        "/.github/actions/",
        "/.github/scripts/",
        "/.github/CODEOWNERS",
        "/checks/",
        "/scripts/",
        "/quality.sh",
        "/Cargo.toml",
        "/Cargo.lock",
        "/rust-toolchain.toml",
    ] {
        assert!(paths.contains(path), "{path} has no owner");
        let path = root().join(path.trim_start_matches('/'));
        assert!(path.exists(), "{} is gone", path.display());
    }
}

#[test]
fn the_scanners_image_has_the_release_of_rust_that_the_examples_use() {
    let toolchain = read("rust-toolchain.toml");
    let release = Regex::new(r#"channel = "([0-9.]+)""#).unwrap();
    let release = &release.captures(&toolchain).expect("a release")[1];
    let image = format!("FROM rust:{release}-");
    assert!(read(".oss-scanner/Dockerfile").contains(&image));
}

#[test]
fn the_changelog_says_which_issue_drove_each_change() {
    let text = read("CHANGELOG.md");
    assert!(text.starts_with("# Changelog\n"));
    assert!(text.contains("https://keepachangelog.com/"));
    assert!(text.contains("\n## [Unreleased]\n"));
    let issue = Regex::new(r"\(#\d+\)").unwrap();
    // An entry can go on over more lines, which are indented.
    let entries: Vec<_> = text.split("\n- ").skip(1).collect();
    assert!(!entries.is_empty());
    for entry in entries {
        assert!(issue.is_match(entry), "no issue: {entry}");
    }
}

#[test]
fn the_checklist_for_a_pull_request_names_the_changelog() {
    let text = read("CONTRIBUTING.md");
    let mut items = text.lines().filter(|line| line.starts_with("- [ ]"));
    assert!(items.any(|item| item.to_lowercase().contains("changelog")));
}

#[test]
fn the_security_policy_says_whom_to_tell() {
    let text = read("SECURITY.md").to_lowercase();
    assert!(text.contains("service@stsoftware.com.au"));
    assert!(text.contains("vulnerab"));
    // How to bring in a fix before the weekly update would.
    assert!(text.contains("cargo update --package"));
}

#[test]
fn the_readme_opens_with_the_familys_banner() {
    // NEAT-AI draws the banners and replaces them in place, so this repository
    // links to its own and keeps no copy.
    let banner = "https://raw.githubusercontent.com/stSoftwareAU/NEAT-AI/Develop/docs/brand/\
                  social-previews/neat-ai-examples.png";
    let text = read("README.md");
    let opening = text.split("\n## ").next().unwrap();
    assert!(opening.contains(banner));
    let image = Regex::new(r#"<img\b[^>]*\balt="NEAT-AI-Examples[^"]+"#).unwrap();
    assert!(image.is_match(opening), "the banner needs a description");
    assert!(!root().join("docs/brand").exists());
}
