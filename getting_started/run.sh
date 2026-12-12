#!/bin/bash
set -euo pipefail

# Hello NEAT runner
#
# Evolves a small network that learns XOR, prints its answers, and saves
# the champion to .getting-started/champion.json. Start here if you are
# new to NEAT-AI; see getting_started/README.md for a walkthrough.

SCRIPT_DIR="$(cd -P "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd -P)"
cd "${REPO_ROOT}"

# shellcheck source=common/example_runner_preamble.sh
source "${REPO_ROOT}/common/example_runner_preamble.sh"

deno run \
  "${NEAT_EXAMPLE_DENO_FLAGS[@]}" \
  --allow-env="${NEAT_AI_ENV_VARS}" \
  --allow-net=jsr.io \
  ${ALLOW_RUN_ARGS[@]+"${ALLOW_RUN_ARGS[@]}"} \
  getting_started/hello_neat.ts \
  "$@"
