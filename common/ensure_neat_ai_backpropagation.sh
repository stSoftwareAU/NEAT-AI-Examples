#!/bin/bash
# =============================================================================
# SHARED: Ensure the NEAT-AI-Backpropagation library is installed
# =============================================================================
#
# NEAT-AI trains weights and biases (backpropagation) only in Rust, through
# the native library `libneat_ai_backpropagation` from NEAT-AI-Backpropagation.
# Without it, `evolveDir` refuses to start (RustTrainDirError, LIBRARY_MISSING).
#
# See ensure_native_library.sh for where the library comes from. On success
# NEAT_AI_BACKPROP_LIB_PATH is exported; otherwise the function returns 1.
#
# Usage:
#   source "common/ensure_neat_ai_backpropagation.sh"
#   ensure_neat_ai_backpropagation
#
# =============================================================================

# Resolved once at source time — see ensure_native_library.sh.
_ENSURE_NEAT_AI_BACKPROPAGATION_DIR="$(cd -P "$(dirname "${BASH_SOURCE[0]}")" && pwd -P)"

# shellcheck source=common/ensure_native_library.sh
source "${_ENSURE_NEAT_AI_BACKPROPAGATION_DIR}/ensure_native_library.sh"

ensure_neat_ai_backpropagation() {
  ensure_native_library NEAT_AI_BACKPROP_LIB_PATH neat_ai_backpropagation \
    NEAT-AI-Backpropagation "NEAT-AI's training library" \
    "NEAT-AI trains networks only in Rust, so the examples need it."
}

if [[ "${BASH_SOURCE[0]}" == "${0}" ]]; then
  set -euo pipefail
  ensure_neat_ai_backpropagation "$@"
fi
