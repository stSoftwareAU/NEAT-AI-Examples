# Threat model

Short brief for the scanner. Reporting and the emergency dependency-bump procedure are in
[SECURITY.md](../SECURITY.md); contributor conventions are in [AGENTS.md](../AGENTS.md).

## What this project does and where untrusted input enters

NEAT-AI-Examples is a set of runnable Rust demo programs for the NEAT-AI library (the `neat-ai`
crate): XOR, cart-pole, lunar lander, MNIST, TSP, stock-market direction and so on. Each example is
started locally by a developer with `cargo run`, trains a creature, and writes JSON and SVG files
into its own hidden working folder (`.cart-pole/` and so on). There is no server, no network
listener, no authentication and no user data, so the attack surface is small and we rate most
findings low. The inputs worth treating as untrusted are:

- the MNIST files that `mnist_classification/digits.rs` downloads with `curl` from
  `storage.googleapis.com`, which are SHA-256 pinned;
- saved creatures read back from a working folder by the examples that carry on from their last run.

## Components that matter most / least

Most important:

- `mnist_classification/digits.rs`: the digest check, the `.part` file and the parser of the IDX
  format; a bypass that lets unverified bytes through matters;
- SVG emitters, since some of the SVGs are committed and rendered on GitHub;
- `bump_deps.ts` and `.github/workflows/`, which update dependencies with CI credentials.

Lower priority: the training logic and simulators inside each example directory (numeric code on
local data) and `docs/` prose. NEAT-AI itself lives in a separate repository; report library bugs
only through how these examples call it.

## How to exercise it

From `/src`: `deno test --frozen --no-check -A --reporter=dot` runs the repository's checks on its
documents and workflows, and `deno check .` type-checks them. The examples and their tests are in
Rust (`cargo test --locked --release --all-targets`, `cargo run --release --example <name>`);
`quality.sh` lists them all. The image has no Rust toolchain, so read the examples there.

## How you rate severity

- High: a dataset or creature file that runs code, a digest check that can be bypassed, or a
  workflow change that exposes CI secrets.
- Medium: script or markup injection into a committed SVG, or writes outside the working tree.
- Low: denial of service from a malformed local file, excessive memory or CPU in training, and
  anything that needs the developer's own machine or flags to be hostile.

## Anything to leave alone

- Examples are demos, not hardened services; long training runs that use every core are by design.
- Committed `docs/screenshots/` files are generated output.
