//! Checks that the documents agree with the repository that they describe.

use neat_ai_examples_checks::{names, read, root};
use regex::Regex;
use std::collections::BTreeSet;
use std::path::Path;
use std::process::Command;

const AUDIT: &str = "docs/neat_ai_feature_audit.md";

/// Old pull requests are described as they were, so these are history.
const SUMMARIES: &str = "docs/archive/pr-summaries";

fn regex(pattern: &str) -> Regex {
    Regex::new(pattern).unwrap()
}

/// Every Markdown file that Git knows.
fn documents() -> Vec<String> {
    let mut git = Command::new("git");
    git.arg("-C").arg(root()).args(["ls-files", "*.md"]);
    let out = String::from_utf8(git.output().expect("Git starts").stdout).unwrap();
    let files: Vec<_> = out.lines().map(str::to_owned).collect();
    assert!(files.len() > 300, "only {} documents", files.len());
    files
}

/// The folders that hold an example, which are those with a README of its own.
fn examples() -> BTreeSet<String> {
    let not_examples = ["checks", "common", "docs", "quality", "scripts", "target"];
    let found = names("", |path| path.join("README.md").is_file());
    let found = found.into_iter();
    found
        .filter(|name| !name.starts_with('.') && !not_examples.contains(&name.as_str()))
        .collect()
}

/// What is under a heading, up to the next heading of the same level.
fn section<'a>(text: &'a str, heading: &str) -> &'a str {
    let start = text
        .find(heading)
        .unwrap_or_else(|| panic!("no '{heading}'"));
    let (level, rest) = (
        heading.split(' ').next().unwrap(),
        &text[start + heading.len()..],
    );
    rest.split(&format!("\n{level} ")).next().unwrap()
}

/// The lines of every table, without the lines that only draw it.
fn rows(text: &str) -> Vec<&str> {
    let drawn = regex(r"^\|[\s|:-]+\|$");
    let lines = text.lines();
    lines
        .filter(|line| line.starts_with('|') && !drawn.is_match(line))
        .collect()
}

/// The README of each example that a line links to.
fn linked_readmes(line: &str) -> Vec<String> {
    let link = regex(r"\]\(\.\./([a-z0-9_]+/README\.md)\)");
    let found = link.captures_iter(line).map(|found| found[1].to_owned());
    found.collect()
}

/// A text without emphasis and with single spaces, to look for a quotation in.
fn plain(text: &str) -> String {
    let text = text.replace(['*', '_', '`', '~'], "");
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[test]
fn every_link_to_another_file_leads_somewhere() {
    let code = regex(r"(?s)```.*?```|`[^`\n]*`");
    let link = regex(r"\]\(([^)\s]+)\)");
    let mut broken = Vec::new();
    for path in documents() {
        let text = read(&path);
        let text = code.replace_all(&text, "");
        let folder = root().join(&path).parent().unwrap().to_owned();
        for found in link.captures_iter(&text) {
            let target = found[1].split('#').next().unwrap();
            // Descriptions on GitHub had links that start from its root.
            let from_root = path.starts_with(SUMMARIES) && !target.starts_with('.');
            let elsewhere = target.is_empty() || target.contains(':') || from_root;
            if !elsewhere && !folder.join(target).exists() {
                broken.push(format!("{path}: {target}"));
            }
        }
    }
    assert!(broken.is_empty(), "broken links:\n{}", broken.join("\n"));
}

#[test]
fn no_link_goes_to_a_branch_that_the_family_does_not_have() {
    // The family's repositories have Develop and no main.
    let wrong = regex(r"github\.com/stSoftwareAU/NEAT-AI[\w-]*/(blob|tree)/main/");
    for path in documents() {
        let history = path.starts_with(SUMMARIES);
        assert!(history || !wrong.is_match(&read(&path)), "{path}");
    }
}

#[test]
fn every_summary_of_a_pull_request_is_in_one_folder() {
    let summary = regex(r"^pr-summary-\d+\.md$");
    let mut found = 0;
    for path in documents() {
        let path = Path::new(&path);
        let name = path.file_name().unwrap().to_str().unwrap();
        if name.starts_with("pr-summary-") {
            assert_eq!(path.parent(), Some(Path::new(SUMMARIES)), "{name}");
            assert!(summary.is_match(name), "{name}");
            found += 1;
        }
    }
    assert!(found > 250, "only {found} summaries");
    let guide = read("CONTRIBUTING.md");
    assert!(guide.contains(&format!("{SUMMARIES}/pr-summary-")));
}

#[test]
fn a_document_that_gives_a_status_says_of_which_day() {
    let day = regex(r"(?i)as at \d{4}-\d{2}-\d{2}");
    for path in [AUDIT, "docs/factory_adoption.md"] {
        assert!(day.is_match(&read(path)), "{path}");
    }
}

#[test]
fn the_audit_lists_exactly_the_examples_there_are() {
    let text = read(AUDIT);
    let register = rows(section(&text, "## 📚 Per-README accuracy register"));
    let register = register.into_iter().flat_map(linked_readmes);
    let listed: BTreeSet<_> = register.collect();
    let there = examples()
        .into_iter()
        .map(|name| format!("{name}/README.md"));
    assert_eq!(listed, there.collect());
}

#[test]
fn the_audit_quotes_what_the_readmes_say() {
    let (gone, quote) = (regex(r#"~~"([^"]+)"~~"#), regex(r#""([^"]{12,})""#));
    let blames = regex(r"(?i)Misleading|Misrepresent|\*\*Yes");
    let quotes = |pattern: &Regex, row: &str| -> Vec<String> {
        let found = pattern.captures_iter(row);
        found.map(|found| plain(&found[1])).collect()
    };
    let text = read(AUDIT);
    for row in rows(&text) {
        let readmes = linked_readmes(row);
        let readmes: Vec<_> = readmes.iter().map(|path| plain(&read(path))).collect();
        let says = |quote: &String| readmes.iter().any(|text| text.contains(quote));
        for old in quotes(&gone, row) {
            assert!(!says(&old), "struck out, yet still there: {old}");
        }
        if !blames.is_match(row) || row.contains("Resolved") || readmes.is_empty() {
            continue;
        }
        let current = quotes(&quote, &gone.replace_all(row, ""));
        assert!(current.is_empty() || current.iter().any(says), "{row}");
    }
}

/// True when an example's first network comes from its data.
fn starts_from_its_data(example: &str) -> bool {
    let call = regex(r"(?m)^[^/\x22]*training_data::first_network\(");
    let sources = names(example, |path| {
        path.extension().is_some_and(|end| end == "rs")
    });
    let mut sources = sources.iter();
    sources.any(|name| call.is_match(&read(&format!("{example}/{name}"))))
}

#[test]
fn the_list_of_first_networks_made_from_data_is_true() {
    let text = read("docs/factory_adoption.md");
    let name = regex(r"^`([a-z_]+)`$");
    let mut found = 0;
    for row in rows(section(&text, "### Group A")) {
        let cells: Vec<_> = row.split('|').map(str::trim).collect();
        if let Some(example) = name.captures(cells[1]) {
            let listed = cells[2].contains("Migrated");
            assert_eq!(listed, starts_from_its_data(&example[1]), "{row}");
            found += 1;
        }
    }
    assert!(found > 0);
}

#[test]
fn the_list_of_binary_training_files_names_the_file_of_each_example() {
    let text = read("docs/binary_training_stream.md");
    let (name, file) = (
        regex(r"^`([a-z0-9_]+)`$"),
        regex(r"`(\.[a-z0-9-]+/[a-z0-9_/*-]+\.bin)`"),
    );
    let examples = examples();
    let mut found = 0;
    for row in rows(&text) {
        let first = row.split('|').nth(1).unwrap().trim();
        if name
            .captures(first)
            .is_some_and(|name| examples.contains(&name[1]))
        {
            assert!(file.is_match(row), "{row}");
            found += 1;
        }
    }
    assert!(found >= 11, "only {found} examples");
}

#[test]
fn the_examples_that_play_episodes_say_so() {
    let text = read("docs/event-driven-evolution.md");
    for example in examples() {
        let sources = names(&example, |path| {
            path.extension().is_some_and(|end| end == "rs")
        });
        let plays =
            |name: &String| read(&format!("{example}/{name}")).contains("neat_ai::episodes");
        if sources.iter().any(plays) {
            let mut rows = rows(&text).into_iter();
            let named = format!("`{example}`");
            let says = |row: &str| row.contains(&named) && row.contains("neat_ai::episodes");
            assert!(rows.any(says), "{example} is missing");
        }
    }
}

#[test]
fn the_discovery_examples_first_say_what_discovery_is() {
    for path in ["discovery/README.md", "discovery_at_scale/README.md"] {
        let text = read(path);
        let opening = text.split("\n## ").next().unwrap().to_lowercase();
        for words in [
            "science-driven",
            "structural mutation",
            "error-driven",
            "textbook neat",
            "random",
            "saturated",
            "dead",
            "dormant",
            "bimodal",
            "bottleneck",
            "https://github.com/stsoftwareau/neat-ai-discovery",
        ] {
            assert!(opening.contains(words), "{path}: {words}");
        }
    }
}

#[test]
fn the_guide_to_monitoring_is_not_tied_to_one_list_of_issues() {
    let text = plain(&read("docs/monitoring-neat-ai.md"));
    let past = regex(r"(?i)first application|historic|closed|originally|were the");
    for range in regex(r"#\d+\s*[–—-]\s*#\d+").find_iter(&text) {
        let near: String = text[..range.start()].chars().rev().take(160).collect();
        let near: String = near.chars().rev().collect();
        let after: String = text[range.start()..].chars().take(160).collect();
        assert!(
            past.is_match(&format!("{near}{after}")),
            "{}",
            range.as_str()
        );
    }
}
