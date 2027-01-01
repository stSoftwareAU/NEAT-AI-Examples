//! Checks on the scripts that the workflows run.

use neat_ai_examples_checks::policy::INSTALLER;
use neat_ai_examples_checks::root;
use neat_ai_examples_checks::workflow::{all_steps, workflow};
use sha2::{Digest, Sha256};
use std::fs;
use std::io::Write;
use std::path::Path;
use std::process::{Command, Stdio};
use tempfile::TempDir;

/// What a program printed, and whether it succeeded.
struct Ended {
    success: bool,
    out: String,
    err: String,
}

/// Runs Bash with these arguments in `folder`, with `input` on its standard
/// input.
fn bash(arguments: &[&str], folder: &Path, input: &str) -> Ended {
    let mut child = Command::new("bash")
        .args(arguments)
        .current_dir(folder)
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .expect("Bash starts");
    // A script that refuses its arguments may end before it reads its input.
    let _ = child.stdin.take().unwrap().write_all(input.as_bytes());
    let output = child.wait_with_output().unwrap();
    Ended {
        success: output.status.success(),
        out: String::from_utf8(output.stdout).unwrap(),
        err: String::from_utf8(output.stderr).unwrap(),
    }
}

/// Runs a script of this repository, named from its root, in `folder`.
fn script(path: &str, arguments: &[&str], folder: &Path, input: &str) -> Ended {
    let path = root().canonicalize().unwrap().join(path);
    let mut all = vec![path.to_str().unwrap()];
    all.extend(arguments);
    bash(&all, folder, input)
}

/// A new folder with these files in it.
fn folder(files: &[(&str, &str)]) -> TempDir {
    let folder = TempDir::new().unwrap();
    for (name, text) in files {
        let path = folder.path().join(name);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, text).unwrap();
    }
    folder
}

/// A folder with `tool.tar.gz`, whose program `payload` says `words`, and the
/// digest of that file.
fn release(words: &str) -> (TempDir, String) {
    let folder = folder(&[("payload", &format!("#!/bin/bash\necho '{words}'\n"))]);
    let pack = "tar -czf tool.tar.gz payload && rm payload";
    assert!(bash(&["-c", pack], folder.path(), "").success);
    let digest = Sha256::digest(fs::read(folder.path().join("tool.tar.gz")).unwrap());
    (folder, format!("{digest:x}"))
}

/// Runs the installer on a file in `folder`, so that no test needs a network.
fn install(folder: &TempDir, file: &str, rest: &[&str]) -> Ended {
    let url = format!("file://{}/{file}", folder.path().display());
    let mut arguments = vec![url.as_str()];
    arguments.extend(rest);
    script(INSTALLER, &arguments, folder.path(), "")
}

fn installed(folder: &TempDir) -> bool {
    folder.path().join("payload").exists()
}

#[test]
fn the_installer_unpacks_a_program_with_the_right_digest() {
    let (folder, digest) = release("genuine");
    let ended = install(&folder, "tool.tar.gz", &[&digest, "payload"]);
    assert!(ended.success, "{}", ended.err);
    assert_eq!(
        bash(&["-c", "./payload"], folder.path(), "").out,
        "genuine\n"
    );
}

#[test]
fn the_installer_refuses_another_file_under_the_same_name() {
    let (_, expected) = release("genuine");
    let (folder, _) = release("changed");
    let ended = install(&folder, "tool.tar.gz", &[&expected, "payload"]);
    assert!(!ended.success && !installed(&folder));
    assert!(ended.err.contains("mismatch"), "{}", ended.err);
}

#[test]
fn the_installer_refuses_what_is_not_a_digest() {
    let (folder, _) = release("genuine");
    for digest in ["", "deadbeef", "not-a-digest", &"8ACA8DB9".repeat(8)] {
        let ended = install(&folder, "tool.tar.gz", &[digest, "payload"]);
        assert!(!ended.success && !installed(&folder), "'{digest}'");
    }
}

#[test]
fn the_installer_fails_when_the_download_fails() {
    let (folder, digest) = release("genuine");
    let ended = install(&folder, "absent.tar.gz", &[&digest, "payload"]);
    assert!(!ended.success && !installed(&folder));
}

#[test]
fn the_installer_writes_only_where_it_was_told() {
    let (folder, digest) = release("genuine");
    for name in ["../escaped", "/etc/passwd", "sub/payload"] {
        let ended = install(&folder, "tool.tar.gz", &[&digest, name]);
        assert!(!ended.success, "{name}");
    }
}

#[test]
fn the_installer_explains_itself_without_a_program_name() {
    let (folder, digest) = release("genuine");
    let ended = install(&folder, "tool.tar.gz", &[&digest]);
    assert!(!ended.success && ended.err.contains("usage"));
}

/// The answer to "does this change need the check?" for these paths.
fn needed(mode: &str, paths: &[&str]) -> String {
    let path = ".github/scripts/detect_code_changes.sh";
    let ended = script(path, &[mode], &root(), &paths.join("\n"));
    assert!(ended.success, "{}", ended.err);
    ended.out.trim().to_owned()
}

#[test]
fn a_change_to_documents_alone_needs_no_code_checks() {
    let documents = [
        "README.md",
        "docs/archive/pr-summaries/pr-summary-1.md",
        "docs/screenshots/chart.svg",
        "docs/evidence/after.png",
        "LICENSE",
    ];
    assert_eq!(needed("code", &documents), "false");
}

#[test]
fn any_other_file_needs_the_code_checks() {
    for path in [
        "common/run_chart.rs",
        "quality.sh",
        "Cargo.toml",
        ".github/workflows/quality.yml",
        "LICENSE.txt",
    ] {
        assert_eq!(needed("code", &["README.md", path]), "true", "{path}");
    }
    // A script that became a document counts too. The action that calls this
    // one lists both names of such a file (`--no-renames`).
    assert_eq!(needed("code", &["tool.sh", "docs/tool.md"]), "true");
}

#[test]
fn markdown_and_its_settings_need_the_markdown_check() {
    for path in [
        "docs/factory_adoption.md",
        ".markdownlint-cli2.jsonc",
        ".markdownlint.yaml",
        ".markdownlintignore",
        "docs/.markdownlint.json",
        "docs/.markdownlint-cli2.jsonc",
        "docs/archive/.markdownlint.yml",
        ".github/workflows/markdown-lint.yml",
        ".github/scripts/detect_code_changes.sh",
        ".github/actions/detect-changes/action.yml",
        ".github/workflows/detect-changes.yml",
        "docs/café.md",
        // Git's own way to write such a name.
        r#""docs/caf\303\251.md""#,
        r#""docs/a\"b.txt""#,
    ] {
        let paths = ["common/run_chart.rs", path];
        assert_eq!(needed("markdown", &paths), "true", "{path}");
    }
}

#[test]
fn other_files_need_no_markdown_check() {
    let others = [
        "common/run_chart.rs",
        "docs/screenshots/chart.svg",
        "docs/markdownlint_notes.txt",
    ];
    assert_eq!(needed("markdown", &others), "false");
}

#[test]
fn without_a_list_of_changes_every_check_runs() {
    for mode in ["code", "markdown"] {
        assert_eq!(needed(mode, &[]), "true", "{mode}");
        assert_eq!(needed(mode, &["", ""]), "true", "{mode}");
    }
}

#[test]
fn an_unknown_question_is_an_error() {
    let path = ".github/scripts/detect_code_changes.sh";
    for arguments in [&[][..], &["docs"]] {
        let ended = script(path, arguments, &root(), "README.md");
        assert!(!ended.success && ended.out.is_empty());
        assert!(ended.err.contains("usage:"), "{}", ended.err);
    }
}

const GOOD: &str = "#!/bin/bash\nset -euo pipefail\necho hello\n";
const BROKEN: &str = "#!/bin/bash\nset -euo pipefail\necho oops\nfi\n";

/// Runs the Bash syntax check over a folder.
fn syntax(path: &Path) -> Ended {
    let path = path.to_str().unwrap();
    script("quality/bash_syntax.sh", &[path], &root(), "")
}

#[test]
fn every_script_of_this_repository_is_valid_bash() {
    let ended = script("quality/bash_syntax.sh", &[], &root(), "");
    assert!(ended.success, "{}", ended.err);
}

#[test]
fn the_syntax_check_passes_valid_scripts_and_skips_what_is_not_ours() {
    let folder = folder(&[
        ("good.sh", GOOD),
        ("nested/good.sh", GOOD),
        (".git/hooks/broken.sh", BROKEN),
        ("node_modules/package/broken.sh", BROKEN),
    ]);
    let ended = syntax(folder.path());
    assert!(
        ended.success && ended.out.contains("2 script(s)"),
        "{}",
        ended.err
    );
}

#[test]
fn the_syntax_check_names_every_broken_script() {
    let folder = folder(&[("good.sh", GOOD), ("one.sh", BROKEN), ("two.sh", BROKEN)]);
    let ended = syntax(folder.path());
    assert!(!ended.success);
    assert!(ended.err.contains("one.sh") && ended.err.contains("two.sh"));
}

#[test]
fn the_syntax_check_fails_when_it_has_nothing_to_check() {
    let folder = folder(&[("notes.md", "no scripts\n")]);
    let empty = syntax(folder.path());
    assert!(!empty.success && empty.err.contains("no shell scripts"));
    let absent = syntax(&folder.path().join("absent"));
    assert!(!absent.success && absent.err.contains("absent"));
}

/// Runs the script of the ShellCheck workflow in a folder, or returns nothing
/// on a computer without ShellCheck. The workflow's runner has it.
fn shellcheck(folder: &Path) -> Option<Ended> {
    Command::new("shellcheck").arg("--version").output().ok()?;
    let document = workflow("shellcheck.yml");
    let steps = all_steps(&document);
    let mut lints = steps
        .iter()
        .filter(|step| step.run().contains("shellcheck"));
    let run = lints.next().expect("a step that runs ShellCheck").run();
    assert!(lints.next().is_none(), "one step runs ShellCheck");
    Some(bash(&["-c", run], folder, ""))
}

#[test]
fn shellcheck_stops_at_a_warning_in_any_folder() {
    let bad = "#!/bin/bash\ncd /tmp\necho hi\n";
    let folder = folder(&[("clean.sh", GOOD), ("deep/nested/bad.sh", bad)]);
    let Some(ended) = shellcheck(folder.path()) else {
        return;
    };
    assert!(!ended.success);
    assert!(ended.out.contains("SC2164") && ended.out.contains("bad.sh"));
}

#[test]
fn shellcheck_lets_a_remark_pass() {
    let folder = folder(&[("remark.sh", "#!/bin/bash\nfoo=$1\necho $foo\n")]);
    if let Some(ended) = shellcheck(folder.path()) {
        assert!(ended.success, "{}", ended.out);
    }
}

#[test]
fn shellcheck_fails_when_it_has_nothing_to_check() {
    if let Some(ended) = shellcheck(TempDir::new().unwrap().path()) {
        assert!(!ended.success && ended.err.contains("No shell scripts"));
    }
}
