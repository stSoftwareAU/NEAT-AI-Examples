#!/bin/bash
set -euo pipefail

# Quality Assurance Script
#
# This script runs linting, formatting checks, unit tests, and all
# example programs to verify they work correctly. It should be run
# before committing changes to ensure the examples remain functional.

SCRIPT_DIR="$(cd -P "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"
cd "${SCRIPT_DIR}"

# Track overall status
FAILED=0

echo "================================================"
echo "NEAT-AI Examples Quality Check"
echo "================================================"
echo ""

# Function to run an example and check for success
run_example() {
  local name="$1"
  local script="$2"

  echo "----------------------------------------"
  echo "Running: ${name}"
  echo "----------------------------------------"

  if "${script}"; then
    echo ""
    echo "SUCCESS: ${name}"
    echo ""
  else
    echo ""
    echo "FAILED: ${name}"
    echo ""
    FAILED=1
  fi
}

# --- Formatting ---
echo "----------------------------------------"
echo "Running: Deno Format"
echo "----------------------------------------"

if deno fmt; then
  echo ""
  echo "SUCCESS: Deno Format"
  echo ""
else
  echo ""
  echo "FAILED: Deno Format"
  echo ""
  FAILED=1
fi

# --- Bash Syntax ---
# Parses every committed shell script with `bash -n` (Issue #768), the
# same gate the ShellCheck workflow runs on pull requests.
echo "----------------------------------------"
echo "Running: Bash Syntax"
echo "----------------------------------------"

if ./quality/bash_syntax.sh; then
  echo ""
  echo "SUCCESS: Bash Syntax"
  echo ""
else
  echo ""
  echo "FAILED: Bash Syntax"
  echo ""
  FAILED=1
fi

# --- Deno Pin ---
# Every setup-deno step reads `.deno-version`, which holds one exact
# 2.9.x release. The checker is NEAT-AI-core's canonical copy
# (NEAT-AI-core#1059); never edit it here.
echo "----------------------------------------"
echo "Running: Deno Pin"
echo "----------------------------------------"

if ./scripts/check-deno-pin.sh; then
  echo ""
  echo "SUCCESS: Deno Pin"
  echo ""
else
  echo ""
  echo "FAILED: Deno Pin"
  echo ""
  FAILED=1
fi

# --- Rust ---
# The examples (Issue #930): their format, lints and
# tests, then a run of each program. Evolution Showcase takes too long to run
# here, and its tests go through the same steps.
# shellcheck disable=SC2329 # run_example calls it.
rust_examples() {
  cargo fmt --check &&
    cargo clippy --locked --release --all-targets -- -D warnings &&
    cargo test --locked --release --all-targets &&
    cargo run --locked --release --example getting_started &&
    cargo run --locked --release --example xor_classification &&
    cargo run --locked --release --example ockham_pruning &&
    cargo run --locked --release --example intelligent_design &&
    cargo run --locked --release --example discovery &&
    cargo run --locked --release --example crossover &&
    cargo run --locked --release --example mcmc_acceptance &&
    cargo run --locked --release --example memetic_evolution &&
    cargo run --locked --release --example crispr_injection &&
    cargo run --locked --release --example neuron_pruning &&
    cargo run --locked --release --example adaptive_mutation &&
    cargo run --locked --release --example synthetic_synapse &&
    cargo run --locked --release --example discovery_at_scale &&
    cargo run --locked --release --example cart_pole &&
    cargo run --locked --release --example mountain_car &&
    cargo run --locked --release --example snake_game &&
    cargo run --locked --release --example maze_navigation &&
    cargo run --locked --release --example lunar_lander &&
    cargo run --locked --release --example tsp_constructive &&
    cargo run --locked --release --example tsp_two_opt &&
    cargo run --locked --release --example stock_market &&
    cargo run --locked --release --example mnist_classification
}
run_example "Rust examples" rust_examples

# --- Linting ---
echo "----------------------------------------"
echo "Running: Deno Lint"
echo "----------------------------------------"

if deno lint; then
  echo ""
  echo "SUCCESS: Deno Lint"
  echo ""
else
  echo ""
  echo "FAILED: Deno Lint"
  echo ""
  FAILED=1
fi

# --- Type Checking ---
echo "----------------------------------------"
echo "Running: Deno Type Check"
echo "----------------------------------------"

if deno check ./**/*.ts; then
  echo ""
  echo "SUCCESS: Deno Type Check"
  echo ""
else
  echo ""
  echo "FAILED: Deno Type Check"
  echo ""
  FAILED=1
fi

# --- Unit Tests ---
echo "----------------------------------------"
echo "Running: Unit Tests"
echo "----------------------------------------"

# shellcheck source=common/ensure_neat_ai_backpropagation.sh
source "${SCRIPT_DIR}/common/ensure_neat_ai_backpropagation.sh"
ensure_neat_ai_backpropagation
# shellcheck source=common/ensure_neat_ai_library.sh
source "${SCRIPT_DIR}/common/ensure_neat_ai_library.sh"
ensure_neat_ai_library
# shellcheck source=common/ensure_neat_ai_native_scorer.sh
source "${SCRIPT_DIR}/common/ensure_neat_ai_native_scorer.sh"
ensure_neat_ai_native_scorer
rust_scorer_allow_run_args
# Do NOT default to "true" here: with no NEAT-AI-scorer clone the helper
# unsets the variable so NEAT-AI uses its built-in WebAssembly scorer.
export NEAT_AI_RUST_SCORER_ENABLED="${NEAT_AI_RUST_SCORER_ENABLED:-false}"
export NEAT_AI_RUST_SCORER_BINARY_PATH="${NEAT_AI_RUST_SCORER_BINARY_PATH:-}"

DENO_TEST_ALLOW_RUN="df,bash,git,deno"
if [[ -n "${NEAT_AI_RUST_SCORER_BINARY_PATH:-}" ]]; then
  DENO_TEST_ALLOW_RUN="${DENO_TEST_ALLOW_RUN},${NEAT_AI_RUST_SCORER_BINARY_PATH}"
fi

DENO_TEST_FLAGS=(
  --frozen
  --v8-flags=--max-old-space-size=8192
  --no-check
  --allow-read
  --allow-write
  --allow-env
  --allow-net
  --allow-ffi
  --allow-run="${DENO_TEST_ALLOW_RUN}"
  # Quiet on success; failures still print in full (#885).
  --reporter=dot
)

if deno test --parallel "${DENO_TEST_FLAGS[@]}" \
  --ignore=mnist_classification/evolve_integration_test.ts,mnist_classification/exploration_campaign_driver_test.ts; then
  echo ""
  echo "SUCCESS: Unit Tests (parallel)"
  echo ""
else
  echo ""
  echo "FAILED: Unit Tests (parallel)"
  echo ""
  FAILED=1
fi

echo "----------------------------------------"
echo "Running: MNIST evolveDir integration tests (isolated processes)"
echo "GitHub Actions runners are CPU-only; tests use timeoutMinutes: 0"
echo "and discoverySampleRate: -1 so evolveDir never schedules Discovery."
echo "----------------------------------------"

# Each filter runs through quality/run_filtered_test.sh: `deno test --filter`
# exits 0 when nothing matches, so a stale filter would silently run no test (#948).
EVOLVE_INTEGRATION_FILTERS=(
  "evolveResultToMultiRunSample carries"
  "evolveMnistClassifier returns finite"
  "resume flow"
  "--fresh wipes"
  "rejects --target-error"
  "DEFAULT_MULTI_RUN_TARGET_ERROR"
  "reports argv --timeout"
)

EVOLVE_INTEGRATION_FAILED=0
for filter in "${EVOLVE_INTEGRATION_FILTERS[@]}"; do
  if ! ./quality/run_filtered_test.sh mnist_classification/evolve_integration_test.ts \
    "${filter}" "${DENO_TEST_FLAGS[@]}"; then
    EVOLVE_INTEGRATION_FAILED=1
  fi
done

if [[ "${EVOLVE_INTEGRATION_FAILED}" -eq 0 ]]; then
  echo ""
  echo "SUCCESS: MNIST evolveDir integration tests"
  echo ""
else
  echo ""
  echo "FAILED: MNIST evolveDir integration tests"
  echo ""
  FAILED=1
fi

echo "----------------------------------------"
echo "Running: MNIST exploration-campaign driver tests (isolated processes)"
echo "Same evolveDir constraints as above; both the working root and the"
echo "recorded-artefact base dir are temp directories (issue #727)."
echo "----------------------------------------"

# Same wrapper as above: a filter that runs no test fails instead of passing (#948).
EXPLORATION_CAMPAIGN_FILTERS=(
  "records one phase per schedule entry"
  "resumes from the persisted champion"
  "rejects when there is no saved champion"
  "round-trips a persisted calibration record"
  "derives a four-rung ladder"
)

EXPLORATION_CAMPAIGN_FAILED=0
for filter in "${EXPLORATION_CAMPAIGN_FILTERS[@]}"; do
  if ! ./quality/run_filtered_test.sh mnist_classification/exploration_campaign_driver_test.ts \
    "${filter}" "${DENO_TEST_FLAGS[@]}"; then
    EXPLORATION_CAMPAIGN_FAILED=1
  fi
done

if [[ "${EXPLORATION_CAMPAIGN_FAILED}" -eq 0 ]]; then
  echo ""
  echo "SUCCESS: MNIST exploration-campaign driver tests"
  echo ""
else
  echo ""
  echo "FAILED: MNIST exploration-campaign driver tests"
  echo ""
  FAILED=1
fi

# Summary
echo "================================================"
echo "Quality Check Summary"
echo "================================================"

if [ "${FAILED}" -eq 0 ]; then
  echo ""
  echo "All examples passed!"
  echo ""
  exit 0
else
  echo ""
  echo "Some examples failed. Please check the output above."
  echo ""
  exit 1
fi
