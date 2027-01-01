//! What the checks on this repository share: where its files are, how to read
//! a workflow, and the rules that every workflow keeps.

pub mod policy;
pub mod workflow;

use std::path::{Path, PathBuf};
use std::{fs, io};

/// The folder that holds the whole repository.
pub fn root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..")
}

/// The text of a file, named from the repository's root.
pub fn read(path: &str) -> String {
    fs::read_to_string(root().join(path)).unwrap_or_else(|error| panic!("{path}: {error}"))
}

/// The names in a folder that `keep` accepts, in order. The folder is named
/// from the repository's root, and `keep` is given each entry's full path.
pub fn names(folder: &str, keep: impl Fn(&Path) -> bool) -> Vec<String> {
    let entries = fs::read_dir(root().join(folder)).and_then(Iterator::collect);
    let entries: io::Result<Vec<fs::DirEntry>> = entries;
    let mut names: Vec<String> = entries
        .unwrap_or_else(|error| panic!("{folder}: {error}"))
        .iter()
        .filter(|entry| keep(&entry.path()))
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .collect();
    names.sort();
    names
}
