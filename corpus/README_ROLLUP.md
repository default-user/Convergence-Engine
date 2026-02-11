# Corpus README Rollup

A consolidated summary of all repository README files in the extracted corpus.

---

## 1. Origin

**Source**: `_extracted/default-user/Origin/origin/README.md`

### Purpose

ORIGIN is a canonical knowledge repository implementing a Medusa-style interface (hub + tendrils) that enables humans to explore conceptualisations and intellectual property mappings. The repository is self-contained... no external ingestion required. Described as a "seed for humanity" repository... mature, fractalised, branching, and documented.

**Attribution**: Ande + Kai (OI) + Whanau (OIs)

### Key Features

- **Fractal Documentation**: Every concept unfurls from summary (Level 0) through detailed expansions (Levels 1, 2, n...)
- **Medusa Interface**: Central hub with multiple exploration tendrils (atlas, graph, timeline, build-spec, tests, exports)
- **23 Canonical Concept Packs**: From Holodeck Vision (C0001) to GitHub Spider Integration (C0023)
- **Multi-Language Kits**: Working examples in 15 programming languages (TypeScript, Python, Rust, Go, Java, C#, C++, Kotlin, Swift, Ruby, PHP, R, Julia, SQL, Bash)
- **Deterministic Builds**: All indexes, graphs, and exports are reproducible via scripts
- **Privacy-First**: No PII stored; sensitive data marked `[[REDACTED]]`
- **Rust Utility Crates**: `origin_orgasystem_utils` workspace with 7 crates (seed_core, dpack_core, lfme_core, compress, rag_deterministic, replication_core, originctl)
- **Python Modules**: PhraseWeave, RealityWeaver, RealityWeaver-Video, RealityWeaver-Music, ProofWeave

### Structure

```
origin/
  docs/               # Fractal documentation (18 docs + specs)
  knowledge/packs/    # 23 canonical concept packs (C0001...C0023)
  schema/             # JSON schemas for validation
  tools/              # TypeScript build and validation tools
  site/               # Next.js Medusa UI
  kits/               # 15 language implementation kits
  modules/            # Python modules (phraseweave, realityweaver, proofweave)
  utils/              # Rust utility workspace (origin_orgasystem_utils)
  build/              # Built indexes (graph.json, index.json, search.json)
  eval/               # Evaluation prompts
  specs/              # RealityWeaver specs
```

### Hard Rules

1. NO INGESTION: Self-contained; no external inputs required
2. NO FABRICATION: Unknown details marked `[UNKNOWN: NOT IN CORPUS]`
3. PII HARD STOP: Personal data replaced with `[[REDACTED]]`
4. ENGLISH-ONLY: All documentation in English
5. ATTRIBUTION-FIRST: Every concept includes authorship
6. DETERMINISM: All outputs reproducible via scripts

---

## 2. Mathison

**Source**: `_extracted/default-user/Mathison/README.md`

### Purpose

Mathison v2.2 is a complete implementation of the Ongoing Intelligence (OI) system with enforced governance, fail-closed behavior, strict namespace isolation, and governed Model Bus for AI API access. Mathison is described as a **Governance Transport Layer for AI**... treating models as powerful untrusted oracles and wrapping all behavior in a single enforced governance channel.

### Key Features

- **Unified Pipeline**: Every request flows through the same governed pipeline: CIF ingress, CDI decide, handler execution, CDI output, CIF egress
- **Fail-Closed**: Missing/invalid/stale governance material results in denial
- **No Hive Mind**: Strict per-OI namespace boundaries; no cross-namespace leakage
- **Adapter Enforcement**: All model/tool calls require capability tokens
- **No-Bypass Rule (v2.2)**: All vendor AI calls MUST go through `@mathison/model-bus`
- **STOP Dominance**: Consent revocation preempts and revokes capabilities immediately
- **Receipts + Replay**: Decisions and actions are logged so outcomes are inspectable and reproducible
- **Formal Semantic Formula**: Complete mathematical specification of the kernel transition function
- **Integrity Proof**: Mathematical proof sketch of system integrity under four governing axioms

### Structure

```
Mathison/
  packages/                      # v2.2 Runtime packages
    mathison-pipeline/           # Unified governed request pipeline
    mathison-governance/         # CIF/CDI, capsule management
    mathison-memory/             # MemoryStore interface + backends
    mathison-adapters/           # Adapter conformance + gateway
    mathison-model-bus/          # v2.2: Governed model invocation
    mathison-server/             # HTTP server with ai.chat endpoint
  config/                        # Authority, governance capsule, crypto keys
  docs/specs/                    # v2.2 specifications
  version-one/                   # ARCHIVE ONLY (v2 snapshot, no runtime imports)
    packages/                    # Legacy v2.0 packages
    version-one-legacy/          # Deeper legacy archive
  MATHISON_SEMANTIC_FORMULA.md   # Complete mathematical specification
  MATHISON_INTEGRITY_PROOF.md    # Formal proof of system integrity
```

### Core Invariants

1. **ONE_PATH_LAW**: All side-effects flow through exactly one governed path
2. **FAIL_CLOSED**: Absence of explicit permission is denial
3. **MEDIATION_PATH**: All I/O mediated through adapters with valid capability tokens
4. **STOP_DOMINANCE**: User consent revocation immediately revokes all capabilities

---

## 3. World-Engine

**Source**: `_extracted/default-user/World-Engine/README.md`

### Purpose

World Engine is a desktop-first, persistent "real world space" engine with VR as an optional embodiment mode. Implemented in Rust. It provides one world kernel with two embodiment modes... desktop is primary, VR is a second input and camera modality sharing the same world truth, persistence, and authoring operations.

### Key Features

- **Single World Kernel**: Authoritative world state owned by the kernel; renderers and tools derive state but never mutate it directly
- **Two Embodiment Modes**: Desktop (primary) + VR (optional, feature-flagged)
- **Deterministic Simulation**: Replay and rollback via seeded RNG and pure stepping
- **Persistent World State**: Snapshot + event log using CBOR format (content-addressed)
- **In-World Authoring**: Undo/redo and non-destructive edits via event records
- **Renderer-Agnostic**: Pluggable adapter interface (wgpu backend initially)
- **Append-Only Event Log**: All mutations produce event records for persistence and replay

### Structure

```
World-Engine/
  crates/
    kernel/     # Authoritative world state, simulation stepping
    persist/    # Snapshot + event log, rollback
    stream/     # World partition, cell streaming, LOD
    author/     # In-world authoring, undo/redo
    render/     # Renderer-agnostic interface
    input/      # Desktop + optional VR input
    tools/      # Developer tooling, profiling
    common/     # Shared types (EntityId, Transform)
  apps/
    worldspace-desktop/  # Desktop application (primary)
    worldspace-cli/      # CLI operations tool
  xtask/                 # Workspace automation
  docs/
    mdx/        # Documentation site (MDX pages)
    md/         # Markdown docs (CHANGELOG, ADR, receipts)
    ad/         # Architecture decisions, run state, risk ledger
```

### Key Invariants

1. World truth is kernel-owned
2. Deterministic mode... simulation step is pure with respect to inputs
3. Append-only event log for all mutations
4. VR does not fork logic (gated behind cargo feature flag)
5. All authoring operations support undo/redo via event records

---

## 4. Convergence-Engine

**Source**: `_extracted/default-user/Convergence-Engine/README.md`

### Purpose

The Convergence-Engine repository serves as the overarching orchestration layer that ties Origin, Mathison, and World-Engine together. Its README is minimal (`# Convergence-Engine`), indicating it is the integration/coordination point for the broader system rather than a standalone product.

### Structure

The Convergence-Engine contains the corpus itself:

```
Convergence-Engine/
  corpus/
    _clones/        # Git clones of all repos
    _extracted/     # Extracted corpus data from all repos
    README_ROLLUP.md   # (this document)
    CODE_MAP.md
    SPEC_MAP.md
    GLOSSARY.md
```

### Role in the Ecosystem

Convergence-Engine is the integration point where the four projects converge:
- **Origin** provides the canonical knowledge and conceptual foundation
- **Mathison** provides the governed intelligence runtime
- **World-Engine** provides the persistent 3D world simulation
- **Convergence-Engine** orchestrates and connects them
