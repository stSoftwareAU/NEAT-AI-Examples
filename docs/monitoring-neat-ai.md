# Monitoring NEAT-AI during long-running campaigns

This document defines the procedure the worker follows when monitoring
[NEAT-AI](https://github.com/stSoftwareAU/NEAT-AI) and its `stSoftwareAU/*` supporting libraries
during a re-evolve or other long-run campaign, across the campaign's tracked issues. It is the
single reference the running worker reads before raising a defect issue in a library repo.

The procedure is general: apply it to whichever issues the current campaign tracks. Issues #371–#390
were the first application and are now closed; nothing here is specific to them.

## 1. In-scope repos

Defect issues may be filed in the following `stSoftwareAU/*` repos:

- [`stSoftwareAU/NEAT-AI`](https://github.com/stSoftwareAU/NEAT-AI) — the library itself, the crate
  `neat-ai`.
- [`stSoftwareAU/NEAT-AI-core`](https://github.com/stSoftwareAU/NEAT-AI-core) — the creature, its
  activation, mutation and crossover.
- [`stSoftwareAU/NEAT-AI-Backpropagation`](https://github.com/stSoftwareAU/NEAT-AI-Backpropagation)
  — the trainer.
- [`stSoftwareAU/NEAT-AI-scorer`](https://github.com/stSoftwareAU/NEAT-AI-scorer) — scores a
  population on a folder of data.
- [`stSoftwareAU/NEAT-AI-Discovery`](https://github.com/stSoftwareAU/NEAT-AI-Discovery) — suggests
  changes of structure.
- [`stSoftwareAU/NEAT-AI-Ockham`](https://github.com/stSoftwareAU/NEAT-AI-Ockham) — trims a finished
  network, in the example `ockham_pruning`.

**Out of scope.** Third-party dependencies (anything not under the `stSoftwareAU/*` GitHub
organisation) are explicitly out of scope. Do not raise defect issues against them — record the
symptom on the originating campaign issue instead.

### Refreshing the list

The list above must track NEAT-AI's own dependency graph. To refresh it without letting the doc
silently rot, a future contributor should:

1. Run `grep -A 2 '^name = ' Cargo.lock | grep stSoftwareAU | sort -u`. It lists every repository of
   `stSoftwareAU` that the examples are built from.
2. Add any new one to section 1 above and remove any that is no longer there.

## 2. What counts as an abnormal event

The worker should treat any of the following as a library-level defect worth filing during
evolution:

- **Hard failures** — out-of-memory errors / heap exhaustion, process crashes, creature corruption,
  data loss, persistence write failure.
- **Numerical pathologies** — NaN fitness, fitness going to `-Infinity`, or unrecoverable
  divergence.
- **Stability** — silent stalls (no progress for an unreasonable window), repeated or recurring
  warnings, deadlocks, hung workers.
- **Catch-all** — anything the worker reasonably judges to be a library-level defect rather than an
  example-level configuration problem.

Worker judgement applies. When the symptom looks like an example-configuration issue (wrong fitness
function, mis-shaped dataset), fix it in `NEAT-AI-Examples` rather than filing a library defect.

## 3. De-duplication procedure

Before filing a new defect issue in a target repo the worker **MUST** search for an existing open
issue first:

```bash
gh issue list \
  --repo stSoftwareAU/<target> \
  --state open \
  --search "<terms>"
```

Use a small set of likely matching terms — the error class, a signature keyword, or the symptom
phrase. Two or three searches with different phrasings is reasonable.

- If a matching open issue exists, **comment on it** with this run's specifics (link to the
  originating `NEAT-AI-Examples` campaign issue, the NEAT-AI version, the stack trace or signature,
  and the reproduction context) rather than filing a duplicate.
- If no match exists, **file a new issue** using the template in section 4.

## 4. Defect issue template

Use this body when raising a new issue in a target repo:

```markdown
## Originating run

- Campaign issue: stSoftwareAU/NEAT-AI-Examples#<NNN> (the campaign's tracked issue for this run)
- NEAT-AI version: <the version pinned for this campaign, the tag in Cargo.toml>
- NEAT-AI-core revision: <commit SHA, if relevant>

## Error signature

<stack trace, error class, or one-line symptom description>

## Reproduction context

- Example: <e.g. lunar_lander>
- Configuration: <population size, mutation rate, anything non-default>
- Approximate evolution time before the event: <e.g. ~12 min, gen ~430>

## Severity / category

<one of: hard failure / numerical / stability / other>
```

Every field is required. A back-link to the originating campaign issue is non-negotiable — it is how
the human triager finds the run artefacts.

## 5. Checklist snippet (for injection into the campaign's tracked issues)

The block below is the exact Markdown to inject into each campaign issue body's
`Acceptance Criteria` section. The HTML comment markers make the injection idempotent: a re-run of
the injector replaces the existing block in place instead of appending a second copy.

<!-- MONITOR-NEAT-AI-START -->

- [ ] Monitor NEAT-AI behaviour during this run and, on any abnormal event, raise a deduplicated
      defect issue in the responsible `stSoftwareAU/*` repo per
      [`docs/monitoring-neat-ai.md`](../docs/monitoring-neat-ai.md).

<!-- MONITOR-NEAT-AI-END -->

## Procedure overview

```mermaid
flowchart LR
    A[Evolution run for a campaign-tracked example] --> B{Abnormal event detected?}
    B -- No --> Z[Continue]
    B -- Yes --> C[Search target repo for open issue]
    C --> D{Match found?}
    D -- Yes --> E[Comment with run details + back-link]
    D -- No --> F[File new issue with template]
    E --> Z
    F --> Z
```
