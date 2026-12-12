#!/bin/bash
# =============================================================================
# SHARED: Ensure the NEAT-AI-Backpropagation library is installed
# =============================================================================
#
# NEAT-AI 8 trains weights and biases (backpropagation) only in Rust, through
# the native library `libneat_ai_backpropagation` from NEAT-AI-Backpropagation.
# Without it, every `evolveDir` / `evolveDataSet` run still evolves, but each
# training task fails with LIBRARY_MISSING, so the example quietly shows less
# than its README promises. This helper makes that a loud, explained failure.
#
# Where the library comes from, first match wins:
#   1. NEAT_AI_BACKPROP_LIB_PATH, when already set: must name an existing file.
#   2. A NEAT-AI-Backpropagation clone inside this repository (CI checks it
#      out there) or beside it:
#        PARENT_DIR/NEAT-AI-Examples
#        PARENT_DIR/NEAT-AI-Backpropagation
#      Its scripts/runlib.sh builds and installs the library into
#      ${CARGO_HOME:-$HOME/.cargo}/lib, and does nothing when the installed
#      copy is already current.
#   3. A library already installed in ${CARGO_HOME:-$HOME/.cargo}/lib.
#
# On success NEAT_AI_BACKPROP_LIB_PATH is exported, pointing at the library,
# so NEAT-AI loads exactly the copy this helper checked. Otherwise the
# function prints how to fix it and returns 1.
#
# Usage:
#   source "common/ensure_neat_ai_backpropagation.sh"
#   ensure_neat_ai_backpropagation
#
# =============================================================================

# Resolved once at source time — BASH_SOURCE[0] inside called functions would
# otherwise refer to the caller (example_runner_preamble.sh), not this file.
_ENSURE_NEAT_AI_BACKPROPAGATION_DIR="$(cd -P "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"

# Print the path of an installed library in the given directory, if any.
_neat_ai_backpropagation_installed_lib() {
  local lib_dir="$1"
  local name
  for name in libneat_ai_backpropagation.so libneat_ai_backpropagation.dylib \
    neat_ai_backpropagation.dll; do
    if [[ -f "${lib_dir}/${name}" ]]; then
      printf '%s\n' "${lib_dir}/${name}"
      return 0
    fi
  done
  return 1
}

ensure_neat_ai_backpropagation() {
  local tag="[ensure_neat_ai_backpropagation]"

  if [[ -n "${NEAT_AI_BACKPROP_LIB_PATH:-}" ]]; then
    if [[ -f "${NEAT_AI_BACKPROP_LIB_PATH}" ]]; then
      printf '%s using NEAT_AI_BACKPROP_LIB_PATH=%s\n' "${tag}" "${NEAT_AI_BACKPROP_LIB_PATH}" >&2
      export NEAT_AI_BACKPROP_LIB_PATH
      return 0
    fi
    printf '%s NEAT_AI_BACKPROP_LIB_PATH is set to %s, which is not a file.\n' \
      "${tag}" "${NEAT_AI_BACKPROP_LIB_PATH}" >&2
    return 1
  fi

  local repo_root
  repo_root="$(cd -P "${_ENSURE_NEAT_AI_BACKPROPAGATION_DIR}/.." && pwd -P)"
  local parent_dir
  parent_dir="$(cd -P "${repo_root}/.." && pwd -P)"
  local lib_dir="${CARGO_HOME:-${HOME}/.cargo}/lib"

  local clone
  for clone in "${repo_root}/NEAT-AI-Backpropagation" "${parent_dir}/NEAT-AI-Backpropagation"; do
    [[ -d "${clone}" ]] || continue
    if [[ ! -x "${clone}/scripts/runlib.sh" ]]; then
      printf '%s %s has no executable scripts/runlib.sh; update the clone.\n' "${tag}" "${clone}" >&2
      return 1
    fi
    # runlib.sh prints the installed path on stdout; keep stdout for callers.
    if ! (cd "${clone}" && ./scripts/runlib.sh) >&2; then
      printf '%s building NEAT-AI-Backpropagation in %s failed (see above).\n' "${tag}" "${clone}" >&2
      return 1
    fi
    break
  done

  local lib
  if lib="$(_neat_ai_backpropagation_installed_lib "${lib_dir}")"; then
    export NEAT_AI_BACKPROP_LIB_PATH="${lib}"
    return 0
  fi

  cat >&2 <<EOF
${tag} NEAT-AI's training library (libneat_ai_backpropagation) is not installed.

NEAT-AI 8 trains networks only in Rust, so the examples need it. To install it,
clone NEAT-AI-Backpropagation next to this repository (Rust must be installed,
see https://rustup.rs) and run any example again; it is built on first use:

  cd "${parent_dir}"
  git clone https://github.com/stSoftwareAU/NEAT-AI-Backpropagation

Or point NEAT_AI_BACKPROP_LIB_PATH at a library you built yourself.
EOF
  return 1
}

if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
  set -euo pipefail
  ensure_neat_ai_backpropagation "$@"
fi
