# 🔒 Security Policy

This document is the incident-readiness anchor for **NEAT-AI-Examples**. It names who to contact
about a security or supply-chain concern, and how the team fast-tracks a dependency fix during an
incident.

## 📣 Reporting a vulnerability

Please report suspected vulnerabilities, compromised dependencies, or other security concerns
**privately** — do not open a public GitHub issue for an unfixed vulnerability.

- **Disclosure contact:** [service@stsoftware.com.au](mailto:service@stsoftware.com.au)

Include as much detail as you can: the affected file or dependency, how to reproduce the problem,
and the impact you observed. We aim to acknowledge a report promptly and will keep you informed as
we investigate and remediate.

## 🚑 Emergency dependency-bump procedure

The weekly update ([`cargo-upgrade.yml`](.github/workflows/cargo-upgrade.yml)) leaves out every
version from crates.io that has been public for less than 24 hours. A security fix need not wait for
that. Update the one crate by hand, to the version that the advisory names:

```bash
cargo update --package <crate> --precise <fixed version>
./quality.sh
```

Look at what changed in `Cargo.lock`, then raise a pull request with only that change, and name the
advisory in it. A fix in NEAT-AI itself never waits. This moves `Cargo.toml` and `Cargo.lock` to its
newest release:

```bash
./scripts/family-pins.sh
```

```mermaid
flowchart LR
    R["🚨 Suspected issue"] --> C["📣 Email service@stsoftware.com.au"]
    C --> Q["🚑 Update the one crate"]
    Q --> V["✅ ./quality.sh passes"]
    V --> M["🔀 Pull request with the fix"]

    style R fill:#f8d7da,stroke:#dc3545,color:#333
    style C fill:#fff3cd,stroke:#f5a623,color:#333
    style Q fill:#d1ecf1,stroke:#17a2b8,color:#333
    style V fill:#d4edda,stroke:#28a745,color:#333
    style M fill:#d4edda,stroke:#28a745,color:#333
```

## 🔗 Related documents

- [CONTRIBUTING.md](CONTRIBUTING.md) — contribution workflow and the quality gate.
- [README.md](README.md#dependency-updates) — how dependencies are updated and audited.
- [AGENTS.md](AGENTS.md) — guidelines for humans and AI agents.
