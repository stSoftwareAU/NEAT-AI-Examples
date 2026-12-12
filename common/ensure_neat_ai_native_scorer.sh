#!/bin/bash
# =============================================================================
# SHARED: Install rust_scorer from sibling NEAT-AI-scorer, export env
# =============================================================================
#
# Shared helper: install rust_scorer using the sibling canonical runlib and
# export the env vars NEAT-AI reads. The native scorer is optional: with no
# NEAT-AI-scorer clone, NEAT-AI scores with its built-in WebAssembly scorer.
# A clone that is present but fails to build is an error, not a reason to
# carry on quietly without it.
#
# NEAT-AI (JSR @stsoftware/neat-ai) can score via the external binary when:
#   NEAT_AI_RUST_SCORER_ENABLED=true
#   NEAT_AI_RUST_SCORER_BINARY_PATH=<absolute path to rust_scorer>
#
# Sibling layout:
#   PARENT_DIR/NEAT-AI-Examples
#   PARENT_DIR/NEAT-AI-core
#   PARENT_DIR/NEAT-AI-scorer
#
# There is no automatic fetch or circuit breaker — clone the sibling repos
# locally. A build failure returns 1 so the calling run.sh stops.
#
# Usage:
#   source "common/ensure_neat_ai_native_scorer.sh"
#   ensure_neat_ai_native_scorer
#   rust_scorer_allow_run_args
#
# =============================================================================

# Resolved once at source time — see ensure_neat_ai_discovery.sh.
_ENSURE_NEAT_AI_NATIVE_SCORER_DIR="$(cd -P "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"

# Clear any native-scorer configuration so NEAT-AI uses its built-in
# WebAssembly scorer. Only for the "not installed" case: that is a supported
# set-up, not a degraded one.
ensure_neat_ai_native_scorer_use_builtin() {
  local reason="${1:-unknown}"
  unset NEAT_AI_RUST_SCORER_ENABLED
  unset NEAT_AI_RUST_SCORER_BINARY_PATH
  ALLOW_RUN_ARGS=()
  # Consumed by sourced run.sh — reference here so ShellCheck sees a read (SC2034).
  ((${#ALLOW_RUN_ARGS[@]} >= 0))
  printf "[native-scorer] %s; NEAT-AI will use its built-in WebAssembly scorer\n" "${reason}" >&2
}

# Clear any stale native-scorer configuration and report a broken install.
# Returns 1 so callers running under `set -e` stop.
ensure_neat_ai_native_scorer_fail() {
  local reason="${1:-unknown}"
  unset NEAT_AI_RUST_SCORER_ENABLED
  unset NEAT_AI_RUST_SCORER_BINARY_PATH
  ALLOW_RUN_ARGS=()
  ((${#ALLOW_RUN_ARGS[@]} >= 0))
  printf '[native-scorer] ERROR: %s\n' "${reason}" >&2
  printf '[native-scorer] Fix or update the NEAT-AI-scorer clone, or remove it to use the built-in scorer.\n' >&2
  return 1
}

# Populate ALLOW_RUN_ARGS for a scoped --allow-run when rust_scorer is built.
# Callers splice with: ${ALLOW_RUN_ARGS[@]+"${ALLOW_RUN_ARGS[@]}"}
#
# Do not `export` this array — macOS bash 3.2 treats `export ALLOW_RUN_ARGS=(…)`
# as assignment + bare `export ALLOW_RUN_ARGS`, which trips `set -u` and leaves
# the flag unset so Deno never receives --allow-run.
rust_scorer_allow_run_args() {
  ALLOW_RUN_ARGS=()
  if [[ -n "${NEAT_AI_RUST_SCORER_BINARY_PATH:-}" ]]; then
    ALLOW_RUN_ARGS=("--allow-run=${NEAT_AI_RUST_SCORER_BINARY_PATH}")
  fi
  # Consumed by sourced run.sh — reference here so ShellCheck sees a read (SC2034).
  ((${#ALLOW_RUN_ARGS[@]} >= 0))
}

prepend_path_if_dir_exists() {
  local dir="${1:?}"
  [[ -d "${dir}" ]] || return 0
  case ":${PATH}:" in
    *":${dir}:"*) return 0 ;;
  esac
  PATH="${dir}:${PATH}"
  export PATH
}

maybe_load_rust_environment() {
  if command -v cargo >/dev/null 2>&1; then
    return 0
  fi
  if [[ -f "${HOME}/.cargo/env" ]]; then
    # shellcheck disable=SC1091
    source "${HOME}/.cargo/env" >/dev/null 2>&1 || true
  fi
  prepend_path_if_dir_exists "${HOME}/.cargo/bin"
  prepend_path_if_dir_exists "/opt/homebrew/bin"
  prepend_path_if_dir_exists "/usr/local/bin"
}

ensure_neat_ai_native_scorer() {
  local common_dir repo_root parent_dir scorer_repo
  common_dir="${_ENSURE_NEAT_AI_NATIVE_SCORER_DIR}"
  repo_root="$(cd -P "${common_dir}/.." && pwd -P)"
  parent_dir="$(cd -P "${repo_root}/.." && pwd -P)"
  scorer_repo="${parent_dir}/NEAT-AI-scorer"
  if [[ ! -d "${scorer_repo}" ]]; then
    scorer_repo="${repo_root}/NEAT-AI-scorer"
  fi

  maybe_load_rust_environment

  if [[ ! -d "${scorer_repo}" ]]; then
    ensure_neat_ai_native_scorer_use_builtin "NEAT-AI-scorer not found at ${scorer_repo}"
    return 0
  fi

  # The canonical installer owns build intermediates and returns an installed
  # executable. Its lifetime is independent of target cleanup and example runs.
  if [[ ! -f "${scorer_repo}/scripts/runlib.sh" ]]; then
    ensure_neat_ai_native_scorer_fail "scripts/runlib.sh missing in ${scorer_repo}"
    return 1
  fi

  local binary_path
  if ! binary_path="$(cd "${scorer_repo}" && RUSTFLAGS="${RUSTFLAGS:--D warnings}" bash ./scripts/runlib.sh)"; then
    ensure_neat_ai_native_scorer_fail "canonical scorer installation failed"
    return 1
  fi

  if [[ ! -x "${binary_path}" ]]; then
    ensure_neat_ai_native_scorer_fail "installed binary missing or not executable"
    return 1
  fi

  export NEAT_AI_RUST_SCORER_ENABLED="true"
  export NEAT_AI_RUST_SCORER_BINARY_PATH="${binary_path}"
}

# Verify the built rust_scorer advertises support for a NEAT-AI cost name
# (e.g. CROSS_ENTROPY). The probe runs `rust_scorer --help` once at
# preamble time and greps the help text for the cost token — it never
# touches a champion creature or training fixture, so it cannot violate
# the warm-start policy.
#
# Behaviour matrix:
#   * native scorer not configured     → return 0 (built-in scorer in use)
#   * --help fails or prints nothing   → error, return 1
#   * --help advertises the cost       → return 0
#   * --help does NOT advertise it     → error, return 1. NEAT-AI 8 would
#                                         otherwise stop with a scorer error
#                                         part-way through the run.
#
# Used by mnist_classification/recorded_evolution_campaign.sh (issue #502).
ensure_rust_scorer_supports_cost() {
  local cost_name="${1:?cost name required}"
  local binary="${NEAT_AI_RUST_SCORER_BINARY_PATH:-}"
  if [[ -z "${binary}" ]]; then
    return 0
  fi
  if [[ ! -x "${binary}" ]]; then
    printf '[native-scorer] ERROR: NEAT_AI_RUST_SCORER_BINARY_PATH=%s is not executable\n' \
      "${binary}" >&2
    return 1
  fi

  local help_output help_status
  set +e
  help_output="$("${binary}" --help 2>&1)"
  help_status=$?
  set -e

  if [[ "${help_status}" -ne 0 || -z "${help_output}" ]]; then
    printf '[native-scorer] ERROR: could not run %s --help (exit %d) to check cost %s\n' \
      "${binary}" "${help_status}" "${cost_name}" >&2
    return 1
  fi

  if grep -qE "(^|[^A-Z_])${cost_name}([^A-Z_]|$)" <<<"${help_output}"; then
    return 0
  fi

  printf '[native-scorer] ERROR: rust_scorer at %s does NOT advertise cost %s\n' \
    "${binary}" "${cost_name}" >&2
  printf '[native-scorer] Update the sibling NEAT-AI-scorer checkout and rebuild.\n' >&2
  return 1
}

if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
  set -euo pipefail
  ensure_neat_ai_native_scorer
  rust_scorer_allow_run_args
fi
