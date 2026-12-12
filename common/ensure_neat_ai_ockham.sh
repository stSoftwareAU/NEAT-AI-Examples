#!/bin/bash
# =============================================================================
# SHARED: Ensure the NEAT-AI-Ockham pruning tool is installed
# =============================================================================
#
# NEAT-AI-Ockham (`neat_ai_ockham`) takes a creature that is already good at
# its task and tries to remove neurons and synapses without making it worse.
# Only the Ockham example needs it, so its run.sh calls this helper; the
# other examples do not.
#
# Where the tool comes from, first match wins:
#   1. NEAT_AI_OCKHAM_BINARY_PATH, when already set: must name an executable.
#   2. A NEAT-AI-Ockham clone inside this repository (CI checks it out there)
#      or beside it:
#        PARENT_DIR/NEAT-AI-Examples
#        PARENT_DIR/NEAT-AI-Ockham
#      Its scripts/runlib.sh builds and installs the tool into
#      ${CARGO_HOME:-$HOME/.cargo}/bin, and does nothing when the installed
#      copy is already current.
#   3. A tool already installed in ${CARGO_HOME:-$HOME/.cargo}/bin.
#
# On success NEAT_AI_OCKHAM_BINARY_PATH is exported, pointing at the tool.
# Otherwise the function prints how to fix it and returns 1.
#
# Usage:
#   source "common/ensure_neat_ai_ockham.sh"
#   ensure_neat_ai_ockham
#
# =============================================================================

# Resolved once at source time — BASH_SOURCE[0] inside called functions would
# otherwise refer to the caller, not this file.
_ENSURE_NEAT_AI_OCKHAM_DIR="$(cd -P "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"

ensure_neat_ai_ockham() {
  local tag="[ensure_neat_ai_ockham]"

  if [[ -n "${NEAT_AI_OCKHAM_BINARY_PATH:-}" ]]; then
    if [[ -x "${NEAT_AI_OCKHAM_BINARY_PATH}" ]]; then
      printf '%s using NEAT_AI_OCKHAM_BINARY_PATH=%s\n' "${tag}" "${NEAT_AI_OCKHAM_BINARY_PATH}" >&2
      export NEAT_AI_OCKHAM_BINARY_PATH
      return 0
    fi
    printf '%s NEAT_AI_OCKHAM_BINARY_PATH is set to %s, which is not an executable file.\n' \
      "${tag}" "${NEAT_AI_OCKHAM_BINARY_PATH}" >&2
    return 1
  fi

  local repo_root
  repo_root="$(cd -P "${_ENSURE_NEAT_AI_OCKHAM_DIR}/.." && pwd -P)"
  local parent_dir
  parent_dir="$(cd -P "${repo_root}/.." && pwd -P)"
  local bin="${CARGO_HOME:-${HOME}/.cargo}/bin/neat_ai_ockham"

  local clone
  for clone in "${repo_root}/NEAT-AI-Ockham" "${parent_dir}/NEAT-AI-Ockham"; do
    [[ -d "${clone}" ]] || continue
    if [[ ! -x "${clone}/scripts/runlib.sh" ]]; then
      printf '%s %s has no executable scripts/runlib.sh; update the clone.\n' "${tag}" "${clone}" >&2
      return 1
    fi
    # runlib.sh prints the installed path on stdout; keep stdout for callers.
    if ! (cd "${clone}" && ./scripts/runlib.sh) >&2; then
      printf '%s building NEAT-AI-Ockham in %s failed (see above).\n' "${tag}" "${clone}" >&2
      return 1
    fi
    break
  done

  if [[ -x "${bin}" ]]; then
    export NEAT_AI_OCKHAM_BINARY_PATH="${bin}"
    return 0
  fi

  cat >&2 <<HELP
${tag} The NEAT-AI-Ockham pruning tool (neat_ai_ockham) is not installed.

This example needs it. To install it, clone NEAT-AI-Ockham next to this
repository (Rust must be installed, see https://rustup.rs) and run the example
again; it is built on first use:

  cd "${parent_dir}"
  git clone https://github.com/stSoftwareAU/NEAT-AI-Ockham

Or point NEAT_AI_OCKHAM_BINARY_PATH at a neat_ai_ockham you built yourself.
HELP
  return 1
}

if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
  set -euo pipefail
  ensure_neat_ai_ockham "$@"
fi
