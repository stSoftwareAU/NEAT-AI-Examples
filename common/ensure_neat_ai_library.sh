#!/bin/bash
# =============================================================================
# SHARED: Ensure NEAT-AI's own Rust library is installed
# =============================================================================
#
# NEAT-AI reads the options of evolution, scores and discovers through its
# native library `libneat_ai`; without it, it stops with "NEAT-AI needs its
# Rust library". JSR does not carry the library. NEAT-AI's scripts/runlib.sh
# installs it to ${CARGO_HOME:-$HOME/.cargo}/lib/libneat_ai.{so,dylib}.
#
# See ensure_native_library.sh for where the library comes from. On success
# NEAT_AI_LIB_PATH is exported; otherwise the function returns 1.
#
# Usage:
#   source "common/ensure_neat_ai_library.sh"
#   ensure_neat_ai_library
#
# =============================================================================

# Resolved once at source time — see ensure_native_library.sh.
_ENSURE_NEAT_AI_LIBRARY_DIR="$(cd -P "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"

# shellcheck source=common/ensure_native_library.sh
source "${_ENSURE_NEAT_AI_LIBRARY_DIR}/ensure_native_library.sh"

ensure_neat_ai_library() {
  ensure_native_library NEAT_AI_LIB_PATH neat_ai NEAT-AI "NEAT-AI's own library" \
    "NEAT-AI reads the options of evolution, scores and discovers through it, so the examples need it."
}

if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
  set -euo pipefail
  ensure_neat_ai_library "$@"
fi
