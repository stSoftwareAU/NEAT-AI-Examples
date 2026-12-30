#!/bin/bash
# =============================================================================
# SHARED: Ensure one of NEAT-AI's native Rust libraries is installed
# =============================================================================
#
# Sourced by the per-library helpers (ensure_neat_ai_library.sh and
# ensure_neat_ai_backpropagation.sh). It builds the library from a clone when
# it can, and otherwise stops before the run with instructions a beginner can
# follow.
#
# Usage:
#   source "common/ensure_native_library.sh"
#   ensure_native_library ENV_VAR LIBRARY REPOSITORY DESCRIPTION REASON
#
# Where the library comes from, first match wins:
#   1. ENV_VAR, when already set (CI passes the path of a built artefact this
#      way): must name an existing file, or a folder holding the library.
#   2. A REPOSITORY clone inside this repository or beside it:
#        PARENT_DIR/NEAT-AI-Examples
#        PARENT_DIR/REPOSITORY
#      Its scripts/runlib.sh builds and installs the library into
#      ${CARGO_HOME:-$HOME/.cargo}/lib, and does nothing when the installed
#      copy is already current.
#   3. A library already installed in ${CARGO_HOME:-$HOME/.cargo}/lib.
#
# On success ENV_VAR is exported, pointing at the library file, so NEAT-AI
# loads exactly the copy this helper checked. Otherwise the function prints
# how to fix it and returns 1.
#
# =============================================================================

# Resolved once at source time — BASH_SOURCE[0] inside called functions would
# otherwise refer to the caller, not this file.
_ENSURE_NATIVE_LIBRARY_DIR="$(cd -P "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"

# Print the path of the named library in the given directory, if any.
_native_library_in_dir() {
  local lib_dir="$1"
  local library="$2"
  local name
  for name in "lib${library}.so" "lib${library}.dylib" "${library}.dll"; do
    if [[ -f "${lib_dir}/${name}" ]]; then
      printf '%s\n' "${lib_dir}/${name}"
      return 0
    fi
  done
  return 1
}

ensure_native_library() {
  local env_var="$1"
  local library="$2"
  local repository="$3"
  local description="$4"
  local reason="$5"
  local tag="[ensure_${library}]"
  local lib

  local override="${!env_var:-}"
  if [[ -n "${override}" ]]; then
    if [[ -f "${override}" ]]; then
      lib="${override}"
    elif ! lib="$(_native_library_in_dir "${override%/}" "${library}")"; then
      printf '%s %s is set to %s, which is not a file nor a folder holding the library.\n' \
        "${tag}" "${env_var}" "${override}" >&2
      return 1
    fi
    printf '%s using %s=%s\n' "${tag}" "${env_var}" "${lib}" >&2
    export "${env_var}=${lib}"
    return 0
  fi

  local repo_root
  repo_root="$(cd -P "${_ENSURE_NATIVE_LIBRARY_DIR}/.." && pwd -P)"
  local parent_dir
  parent_dir="$(cd -P "${repo_root}/.." && pwd -P)"
  local lib_dir="${CARGO_HOME:-${HOME}/.cargo}/lib"

  local clone
  for clone in "${repo_root}/${repository}" "${parent_dir}/${repository}"; do
    [[ -d "${clone}" ]] || continue
    if [[ ! -x "${clone}/scripts/runlib.sh" ]]; then
      printf '%s %s has no executable scripts/runlib.sh; update the clone.\n' "${tag}" "${clone}" >&2
      return 1
    fi
    # runlib.sh prints the installed path on stdout; keep stdout for callers.
    if ! (cd "${clone}" && ./scripts/runlib.sh) >&2; then
      printf '%s building %s in %s failed (see above).\n' "${tag}" "${repository}" "${clone}" >&2
      return 1
    fi
    break
  done

  if lib="$(_native_library_in_dir "${lib_dir}" "${library}")"; then
    export "${env_var}=${lib}"
    return 0
  fi

  cat >&2 <<EOM
${tag} ${description} (lib${library}) is not installed.

${reason}

To install it, clone ${repository} next to this repository (Rust must be
installed, see https://rustup.rs) and run any example again; it is built on
first use:

  cd "${parent_dir}"
  git clone https://github.com/stSoftwareAU/${repository}

Or point ${env_var} at a library you built yourself.
EOM
  return 1
}
