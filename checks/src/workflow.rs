//! Reading GitHub workflows and the composite actions beside them.

use crate::{names, read};
use yaml_rust2::{Yaml, YamlLoader};

/// A workflow or a composite action, with its file's path for messages.
pub struct Document {
    /// The path from the repository's root.
    pub path: String,
    /// What the file holds.
    pub yaml: Yaml,
}

/// A step of a job or of a composite action.
pub struct Step<'a> {
    /// Where the step is, such as `job 'lint' step 'Install tool'`.
    pub place: String,
    /// The step itself.
    pub yaml: &'a Yaml,
}

impl<'a> Step<'a> {
    /// The step's script, or an empty text.
    pub fn run(&self) -> &'a str {
        self.yaml["run"].as_str().unwrap_or_default()
    }

    /// The action that the step calls, or an empty text.
    pub fn uses(&self) -> &'a str {
        self.yaml["uses"].as_str().unwrap_or_default()
    }
}

/// Reads YAML text that holds one document.
pub fn parse(text: &str) -> Yaml {
    let mut documents = YamlLoader::load_from_str(text).expect("YAML that can be read");
    assert_eq!(documents.len(), 1, "one document in the YAML text");
    documents.remove(0)
}

fn document(path: String) -> Document {
    let yaml = parse(&read(&path));
    Document { path, yaml }
}

/// The workflow with this file name.
pub fn workflow(name: &str) -> Yaml {
    document(format!(".github/workflows/{name}")).yaml
}

/// The file names of all workflows.
pub fn workflow_names() -> Vec<String> {
    let is_yaml = |path: &std::path::Path| {
        path.extension()
            .is_some_and(|end| end == "yml" || end == "yaml")
    };
    let found = names(".github/workflows", is_yaml);
    assert!(!found.is_empty(), "no workflow in .github/workflows");
    found
}

/// Every workflow and every composite action.
pub fn documents() -> Vec<Document> {
    let actions = names(".github/actions", |path| path.is_dir());
    assert!(
        !actions.is_empty(),
        "no composite action in .github/actions"
    );
    let workflows = workflow_names().into_iter();
    workflows
        .map(|name| document(format!(".github/workflows/{name}")))
        .chain(
            actions
                .iter()
                .map(|name| document(format!(".github/actions/{name}/action.yml"))),
        )
        .collect()
}

/// The entries of a mapping, or none when `yaml` is not a mapping.
pub fn entries(yaml: &Yaml) -> Vec<(&str, &Yaml)> {
    yaml.as_hash()
        .into_iter()
        .flatten()
        .map(|(key, value)| (key.as_str().unwrap_or_default(), value))
        .collect()
}

/// A single text or a list of texts, as a list.
pub fn list(yaml: &Yaml) -> Vec<&str> {
    match yaml {
        Yaml::Array(items) => items.iter().filter_map(Yaml::as_str).collect(),
        one => one.as_str().into_iter().collect(),
    }
}

/// Every text inside `yaml`, at any depth.
pub fn texts(yaml: &Yaml) -> Vec<&str> {
    match yaml {
        Yaml::String(text) => vec![text],
        Yaml::Array(items) => items.iter().flat_map(texts).collect(),
        Yaml::Hash(map) => map.values().flat_map(texts).collect(),
        _ => Vec::new(),
    }
}

/// The steps of one job.
pub fn steps_of(job: &Yaml) -> Vec<Step<'_>> {
    steps(job, "")
}

fn steps<'a>(holder: &'a Yaml, place: &str) -> Vec<Step<'a>> {
    let steps = holder["steps"].as_vec().into_iter().flatten();
    steps
        .map(|yaml| {
            let name = yaml["name"].as_str().or(yaml["uses"].as_str());
            let name = name.unwrap_or("unnamed");
            let place = format!("{place}step '{name}'");
            Step { place, yaml }
        })
        .collect()
}

/// Every step of a workflow's jobs and of a composite action.
pub fn all_steps(document: &Yaml) -> Vec<Step<'_>> {
    let jobs = entries(&document["jobs"]).into_iter();
    jobs.flat_map(|(id, job)| steps(job, &format!("job '{id}' ")))
        .chain(steps(&document["runs"], "composite "))
        .collect()
}

/// The steps that check out a repository.
pub fn checkouts<'a>(steps: Vec<Step<'a>>) -> Vec<Step<'a>> {
    let checks_out = |step: &Step| step.uses().starts_with("actions/checkout@");
    steps.into_iter().filter(checks_out).collect()
}
