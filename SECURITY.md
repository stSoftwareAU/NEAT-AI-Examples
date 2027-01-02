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

Dependency bumps normally pass through a 24-hour supply-chain quarantine window (see
[`bump-deps.sh`](bump-deps.sh) and the `VIBE_BUMP_QUARANTINE_HOURS` override it documents). When a
security fix must land faster than that window allows, fast-track it as follows:

```bash
# Skip the quarantine window for this run, then bump and verify.
VIBE_BUMP_QUARANTINE_HOURS=0 ./bump-deps.sh
./quality.sh
```

Review the resulting `deno.json` / `deno.lock` diff, confirm `./quality.sh` passes, then commit and
merge. Use the `VIBE_BUMP_QUARANTINE_HOURS=0` override **only** for a genuine security fast-track;
routine bumps must respect the default 24-hour quarantine.

### Auditable CI fast-lane

The same override is exposed as a manual **workflow_dispatch** input on the
[`Deno Dependency Auto-Bump`](.github/workflows/deno-outdated.yml) workflow, so the bypass is logged
against a run rather than improvised. Trigger it from the Actions tab (or `gh workflow run`) and set
`quarantine_hours` to `0`:

```bash
# Dispatch the auto-bump workflow on a branch with the quarantine window zeroed.
gh workflow run deno-outdated.yml --ref <branch> -f quarantine_hours=0
```

The input defaults to `24`, so an ordinary dispatch keeps the full quarantine; only an explicit `0`
opens the fast-lane, and the chosen value is recorded in the run for audit.

```mermaid
flowchart LR
    R["🚨 Suspected issue"] --> C["📣 Email service@stsoftware.com.au"]
    C --> Q["🚑 VIBE_BUMP_QUARANTINE_HOURS=0 ./bump-deps.sh"]
    Q --> V["✅ ./quality.sh passes"]
    V --> M["🔀 Commit & merge fix"]

    style R fill:#f8d7da,stroke:#dc3545,color:#333
    style C fill:#fff3cd,stroke:#f5a623,color:#333
    style Q fill:#d1ecf1,stroke:#17a2b8,color:#333
    style V fill:#d4edda,stroke:#28a745,color:#333
    style M fill:#d4edda,stroke:#28a745,color:#333
```

## 🔑 Bot push credentials

No workflow pushes with a long-lived shared token: bots push only with a short-lived GitHub App
token for this repository (see [Bot push credentials](README.md#bot-push-credentials)). The CI
fast-lane above needs that App to push its bump. Without it, use the local procedure above.

## 🔗 Related documents

- [CONTRIBUTING.md](CONTRIBUTING.md) — contribution workflow and the quality gate.
- [bump-deps.sh](bump-deps.sh) — supply-chain-aware dependency updater and quarantine knob.
- [AGENTS.md](AGENTS.md) — guidelines for humans and AI agents.
