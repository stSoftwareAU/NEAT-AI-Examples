#!/bin/bash
set -euo pipefail

# Ockham Pruning Runner
#
# Evolves a 4-bit parity network with NEAT-AI, then runs the NEAT-AI-Ockham
# pruning tool on the champion and compares the network before and after.
# Needs two Rust programs from the NEAT-AI family: neat_ai_ockham (from a
# NEAT-AI-Ockham clone) and rust_scorer (from a NEAT-AI-scorer clone).

SCRIPT_DIR="$(cd -P "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd -P)"
cd "${REPO_ROOT}"

# shellcheck source=common/example_runner_preamble.sh
source "${REPO_ROOT}/common/example_runner_preamble.sh"
# shellcheck source=common/ensure_neat_ai_ockham.sh
source "${REPO_ROOT}/common/ensure_neat_ai_ockham.sh"

echo "✂️  Ockham Pruning Demo"
echo ""

ensure_neat_ai_ockham

# Ockham scores every candidate with the native scorer, so the built-in
# WebAssembly scorer that other examples can use is not enough here.
if [[ -z "${NEAT_AI_RUST_SCORER_BINARY_PATH:-}" ]]; then
  cat >&2 <<HELP
[ockham_pruning] This example needs the native scorer (rust_scorer).
Clone NEAT-AI-scorer next to this repository and run the example again;
it is built on first use:

  cd "$(cd "${REPO_ROOT}/.." && pwd -P)"
  git clone https://github.com/stSoftwareAU/NEAT-AI-scorer
HELP
  exit 1
fi

# Scoped permissions (issue #419): shared flags via NEAT_EXAMPLE_DENO_FLAGS;
# this example may start exactly two programs: the scorer and Ockham.

deno run \
  "${NEAT_EXAMPLE_DENO_FLAGS[@]}" \
  --allow-env="${NEAT_AI_ENV_VARS},NEAT_AI_OCKHAM_BINARY_PATH" \
  --allow-net=jsr.io \
  --allow-run="${NEAT_AI_RUST_SCORER_BINARY_PATH},${NEAT_AI_OCKHAM_BINARY_PATH}" \
  ockham_pruning/ockham_pruning.ts \
  "$@"
