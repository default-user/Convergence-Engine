# Architecture

The convergence engine is a Rust workspace that collapses competing high-resolution
models into one coherent, action-bearing truth. It operates through a governed pipeline
with trust-group-based authority and fail-closed semantics.

## Planes

The architecture operates across three planes:

### 1. Corpus Plane

The corpus plane manages ingested source material with full provenance tracking.
Every file is hashed (sha256), every repo is commit-pinned, and every source is
assigned to a trust group.

**Crate:** `convergence-corpus`

- Corpus indexing with sha256 integrity
- Trust group assignment per repo
- Secret scanning and quarantine
- License gate enforcement

### 2. Governance Plane

The governance plane enforces authority through trust groups and policy evaluation.
All decisions flow through fail-closed checks with stop-wins supremacy.

**Crates:** `convergence-governance`, `convergence-model-bus`

- Trust groups (TG0 Authoritative, TG1 Reference, TG2 External, TG3 Personal)
- Fail-closed policy evaluation
- Stop-wins override
- Capability-gated model invocation
- Anti-hive namespace isolation

### 3. Synthesis Plane

The synthesis plane produces outputs from corpus material through governed pipeline
stages. CPACKs configure the synthesis process with layer-priority resolution.

**Crates:** `convergence-cpack`, `convergence-pipeline`, `convergence-pack`

- CPACK-MACRO/1.0 parsing and validation
- Layer priority resolution (general < style < project < task)
- Pipeline stage orchestration with stop-wins checks
- Pack assembly and distribution

## Core Invariants

| Invariant | Description |
|-----------|-------------|
| **Fail-closed** | Absence of explicit permission means DENY |
| **Stop-wins** | User revocation preempts all operations immediately |
| **Anti-hive** | Strict namespace isolation, no cross-boundary leakage |
| **Deterministic** | Same inputs produce same outputs |
| **No invention** | Claims must cite corpus paths and commit hashes |

## Corpus References

- Mathison: `docs/ARCHITECTURE.md` (commit 624dd9e)
- Mathison: `docs/specs/ONE_PATH_LAW.md` (commit 624dd9e)
- World-Engine: `docs/md/ADR/0001-architecture.md` (commit 404818e)
- Origin: `DETERMINISTIC_INTELLIGENCE.md` (commit 1b4e5cf)
