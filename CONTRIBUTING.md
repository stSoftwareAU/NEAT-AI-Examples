# 🤝 Contributing to NEAT-AI-Examples

Thank you for your interest in contributing! This guide covers contributor-specific details. For
project overview, running examples, and testing commands, see [README.md](README.md).

## 📋 Prerequisites

### 🦀 Rust

Install [Rust](https://rustup.rs/) (stable). The examples, their tests and `common/` are written in
it. Cargo fetches and builds NEAT-AI and everything it is made of.

### 🦕 Deno

Install [Deno](https://deno.land/) 2.x. The repository's checks of its documents, scripts and
workflows (`*_test.ts`) are written for it, and `deno fmt` formats the Markdown. No example needs
it.

## 🔄 Development Workflow

Before submitting any changes, run the full quality gate (`./quality.sh`), which runs
`quality/bash_syntax.sh` (a `bash -n` syntax gate over every shell script),
`scripts/check-deno-pin.sh` (the family's Deno pin check), `deno lint`, `deno fmt --check`,
`deno test`, `cargo fmt --check`, `cargo clippy`, `cargo test`, and every example. See
[Quality Check](README.md#-quality-check) in the README for full details on each step.

> [!TIP]
> Run `./quality.sh` early and often — it catches lint, formatting, test, and runtime issues all in
> one go!

## 📚 PR Summaries

Every PR ships a summary describing what changed and why. Summaries are the project's durable memory
of what worked and what failed, so they all live in **one** place:

```text
docs/archive/pr-summaries/pr-summary-<PR>.md
```

Nothing else belongs in `docs/archive/` — a summary written to `docs/`, or loose in `docs/archive/`,
splits the corpus so a glob over the canonical path silently misses it. `docs/archive_test.ts`
enforces the layout and checks that relative links inside each summary still resolve (paths are
relative to the summary, so the repository root is `../../../`).

## 🆕 Adding a New Example

Each example is a folder with one program, its tests and a README:

```mermaid
flowchart LR
    subgraph new ["🆕 my_example/"]
        MOD["🦀 my_example.rs<br/>The program and its tests"]
        DOC["📖 README.md<br/>What it shows"]
    end

    COMMON["📦 common/<br/>Shared code"]
    CARGO["📋 Cargo.toml<br/>[[example]]"]
    QUALITY["✅ quality.sh and quality.yml<br/>Run the example"]
    README["📖 README.md<br/>The map of every example"]

    COMMON --> MOD
    MOD --> CARGO
    CARGO --> QUALITY
    DOC --> README

    style new fill:#d4edda,stroke:#28a745,color:#333
    style COMMON fill:#f5a623,stroke:#333,color:#fff
    style CARGO fill:#9b59b6,stroke:#333,color:#fff
    style QUALITY fill:#2ecc71,stroke:#333,color:#fff
    style README fill:#3498db,stroke:#333,color:#fff
```

Use these steps to add a new one:

### 1. 📝 Write the program

Create `my_example/my_example.rs`. Open it with a comment that says in numbered steps what the
program does; [`getting_started/getting_started.rs`](getting_started/getting_started.rs) is the
shortest to copy from. Take from [`common/`](AGENTS.md#-shared-utilities) what several examples
already share, such as the charts:

```rust
use neat_ai::evolve::{Judge, Setup, evolve};
use neat_ai_examples::line_chart::{Line, LineChart};
```

Write what the program makes into a hidden folder of its own (`.my-example/`), never into a file
that Git tracks.

If your example needs a real-world dataset, do **not** commit the raw data. Download it when the
program runs, check its SHA-256 digest, and keep it in the working folder, as
[`mnist_classification/digits.rs`](mnist_classification/digits.rs) does.

### 2. 🧪 Write its tests

Put them in the same file, in a `#[cfg(test)] mod tests`. Tests must be "what" tests: call real
functions with test data and assert on what comes back. See [AGENTS.md](AGENTS.md) for the full
testing philosophy.

### 3. 📋 Name it in Cargo.toml

```toml
[[example]]
name = "my_example"
path = "my_example/my_example.rs"
test = true
```

### 4. ✅ Run it in the quality gate

Add it to `rust_examples` in `quality.sh`, and as a step to the `rust-examples` job in
`.github/workflows/quality.yml`:

```bash
cargo run --locked --release --example my_example
```

Keep a run short: the job runs every example, one after the other.

### 5. 📖 Write its README.md

Say what the example demonstrates, how it works, how to run it and what to expect. Then add it to
the lists in the [README.md](README.md) of this repository.

### 6. ✔️ Verify

Run the full quality gate to confirm everything passes:

```bash
./quality.sh
```

## 🎨 Code Style

### 🇦🇺 Australian English

All code, comments, and documentation **must** use Australian English spelling. Here is a quick
reference for common words:

| ✅ Australian English | ❌ American English |
| --------------------- | ------------------- |
| colour                | color               |
| behaviour             | behavior            |
| organisation          | organization        |
| favour                | favor               |
| metre                 | meter               |
| centre                | center              |
| optimise              | optimize            |
| analyse               | analyze             |
| licence (noun)        | license             |
| artefact              | artifact            |
| recognise             | recognize           |
| summarise             | summarize           |
| categorise            | categorize          |
| standardise           | standardize         |
| customise             | customize           |
| initialise            | initialize          |

See [AGENTS.md](AGENTS.md) for the complete set of spelling conventions.

### ✨ Formatting

`cargo fmt` formats the Rust code. `deno fmt`, with the configuration in `deno.json`, formats
everything else:

- 2-space indentation (no tabs)
- 100-character line width
- Double quotes

> [!TIP]
> Run `cargo fmt` and `deno fmt` before committing to auto-fix formatting issues.

## ✔️ Pull Request Checklist

Before submitting a pull request, verify the following:

- [ ] `./quality.sh` passes — lint, format, tests, and examples all succeed
- [ ] New code has corresponding unit tests (in the same file, in `mod tests`)
- [ ] Australian English spelling is used throughout 🇦🇺
- [ ] `README.md` is updated if your change adds or modifies an example
- [ ] [`CHANGELOG.md`](CHANGELOG.md) has an `[Unreleased]` entry if the change is notable (a
      behaviour shift, a new example, or a dependency bump that changes results)
- [ ] The PR summary is written to `docs/archive/pr-summaries/pr-summary-<PR>.md` (see
      [PR Summaries](#-pr-summaries))
- [ ] Commit messages are clear and reference the relevant issue number
- [ ] The PR targets the `Develop` branch

### 🗄️ PR-summary archive

Every PR summary lives at `docs/archive/pr-summaries/pr-summary-<PR>.md` — one flat directory, one
naming convention, no exceptions. That directory is the project's durable record of what worked and
what failed, so it must stay greppable as a single corpus: a summary written anywhere else (the
`docs/` root, or the old flat `docs/archive/` path) is invisible to anyone globbing the archive.
`docs/archive_test.ts` enforces the layout (issue
[#792](https://github.com/stSoftwareAU/NEAT-AI-Examples/issues/792)).

## 🔐 Code Owners & Branch Protection

Privileged surfaces — the GitHub Actions workflows under `.github/workflows/`, the local composite
actions under `.github/actions/` (they run inside those jobs, with the same secrets in scope), and
the supply-chain scripts (`bump-deps.sh`, `bump_deps.ts`, `quality.sh`) — are guarded by
[`.github/CODEOWNERS`](.github/CODEOWNERS). These paths run with secrets beyond the default
`GITHUB_TOKEN` (the write-capable `ACTIONS_PUSH` PAT and `CODECOV_TOKEN`), so a change to them must
be reviewed by [`@stSoftwareAU/developers`](https://github.com/orgs/stSoftwareAU/teams/developers).

For the CODEOWNERS rule to be enforced at merge time, the `Develop` branch protection rule must have
**Require review from Code Owners** enabled. Recommended companion settings (repo-level GitHub
configuration, not visible from the clone):

- at least one required PR approval before merge to `Develop`;
- block direct push and force-push to `Develop`;
- require a linear history (for the rebase/squash workflow).

## 💬 Getting Help

If you have questions about the project or need guidance, open a GitHub issue or check the existing
documentation:

- 📖 [README.md](README.md) — project overview, examples, testing, and linting
- 🤖 [AGENTS.md](AGENTS.md) — AI agent instructions and detailed testing guidelines
