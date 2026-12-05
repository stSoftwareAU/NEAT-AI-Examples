# Preserve scorer availability across Rust build cleanup

Refs [NEAT-AI #4212](https://github.com/stSoftwareAU/NEAT-AI/issues/4212).

The native scorer preamble now uses the sibling canonical installer and its installed executable.
Build intermediates can be reclaimed without deleting the binary needed by a running example. Failed
installation clears stale native configuration and retains the existing JS fallback. The hosted CI
cache is explicitly caller-owned and logged. Evolution initialisation is unchanged.

Validation: eight native-scorer behavioural tests and eleven workflow tests pass; ShellCheck and
targeted Deno lint pass. The full quality gate was attempted but could not complete because Rust was
unavailable and its toolchain download failed.
