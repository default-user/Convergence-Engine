# Corpus Code Map

A structural map of code across all repositories in the extracted corpus.

---

## 1. Origin

### 1.1 Rust Crates (`origin/utils/origin_orgasystem_utils/`)

Cargo workspace with `resolver = "2"`. All crates are edition 2021, MIT licensed.

| Crate | Path | Role | Key Source Files |
|-------|------|------|-----------------|
| `seed_core` | `crates/seed_core/` | Core seed data structures and operations | `src/lib.rs` |
| `dpack_core` | `crates/dpack_core/` | Knowledge pack management, manifests, policies | `src/lib.rs`, `src/pack.rs`, `src/manifest.rs`, `src/policy.rs`, `src/receipt.rs` |
| `lfme_core` | `crates/lfme_core/` | LFME compression engine with Denotum support | `src/lib.rs`, `src/denotum.rs`, `src/canonical.rs`, `src/parser.rs`, `src/validator.rs` |
| `compress` | `crates/compress/` | Compression/decompression utilities | `src/lib.rs`, `src/compress.rs`, `src/decompress.rs`, `src/frame.rs` |
| `rag_deterministic` | `crates/rag_deterministic/` | Deterministic retrieval-augmented generation | `src/lib.rs`, `src/retrieve.rs`, `src/embed.rs`, `src/index.rs`, `src/chunk.rs` |
| `replication_core` | `crates/replication_core/` | Replication and gating logic | `src/lib.rs`, `src/replicate.rs`, `src/gate.rs` |
| `originctl` | `crates/originctl/` | CLI tool for Origin operations | `src/main.rs`, `src/commands.rs` |

**Shared Dependencies**: serde, serde_json, serde_yaml, sha2, hex, clap, thiserror, walkdir, tempfile, anyhow, chrono, zstd, proptest, rand.

### 1.2 Python Modules (`origin/modules/`)

| Module | Path | Role |
|--------|------|------|
| `phraseweave` | `modules/phraseweave/` | Reversible byte transformation using dictionary-based encoding (PWV1 format) |
| `realityweaver` | `modules/realityweaver/` | Block-based compression container with adaptive codec racing (RWV1 format) |
| `realityweaver_video` | `modules/realityweaver_video/` | Video container format with decision provenance (RWV-VIDEO-V1) |
| `realityweaver_music` | `modules/realityweaver_music/` | Music-specific RealityWeaver variant |
| `proofweave` | `modules/proofweave/` | Formal proof system with natural deduction (PWOF format, PWK ruleset) |

### 1.3 TypeScript Tools (`origin/tools/` via `package.json`)

Build, validation, and query tools invoked through npm scripts:

| Script | Tool | Role |
|--------|------|------|
| `validate` | `tools/validate.ts` | Validate all packs against JSON schema |
| `build:index` | `tools/build-index.ts` | Build `packs.index.json` |
| `build:graph` | `tools/build-graph.ts` | Build `graph.json` (concept graph) |
| `build:search` | `tools/build-search.ts` | Build `search.json` (search index) |
| `build:timeline` | `tools/build-timeline.ts` | Build `timeline.json` |
| `query` | `tools/query.ts` | Query the knowledge base |
| `explain` | `tools/explain.ts` | Generate explanations |
| `test` | `tools/run-tests.ts` | Run the test suite |
| `determinism-check` | `tools/determinism-check.ts` | Verify deterministic outputs |
| `export:public` | `tools/export-public.ts` | Export public-only packs |
| `archive` | `tools/archive.ts` | Build downloadable terminal archives |

**Dependencies**: ajv (JSON schema validation), archiver, js-yaml, TypeScript, ts-node.

### 1.4 Next.js Site (`origin/site/`)

Medusa UI web application built with Next.js:

| Page | Path | Role |
|------|------|------|
| Hub | `src/pages/index.tsx` | Central navigation hub |
| Atlas | `src/pages/atlas.tsx` | Browse and search packs |
| Graph | `src/pages/graph.tsx` | Interactive concept graph |

### 1.5 Language Kits (`origin/kits/`)

Working examples in 15 languages: `bash`, `cpp`, `csharp`, `go`, `java`, `julia`, `kotlin`, `php`, `python`, `r`, `ruby`, `rust`, `sql`, `swift`, `typescript`.

### 1.6 Knowledge Packs (`origin/knowledge/packs/`)

23 concept packs (C0001...C0023), each containing `pack.yaml` and `content.mdx`.

### 1.7 Build Artifacts (`origin/build/`)

| Artifact | Role |
|----------|------|
| `index.json` | Pack index |
| `graph.json` | Concept relationship graph |
| `search.json` | Search index |

---

## 2. Mathison

### 2.1 v2.2 Runtime Packages (`packages/`)

Active packages for the current Mathison architecture:

| Package | Path | Role |
|---------|------|------|
| `@mathison/pipeline` | `packages/mathison-pipeline/` | Unified governed request pipeline (ExecuteRequest, HandlerRegistry, PipelineExecutor) |
| `@mathison/governance` | `packages/mathison-governance/` | CIF/CDI enforcement, capsule management, governance proofs |
| `@mathison/memory` | `packages/mathison-memory/` | MemoryStore interface with PostgreSQL and SQLite backends |
| `@mathison/adapters` | `packages/mathison-adapters/` | Adapter conformance contract and capability-gated gateway |
| `@mathison/model-bus` | `packages/mathison-model-bus/` | Governed model invocation (OpenAI, Anthropic adapters) |
| `@mathison/server` | `packages/mathison-server/` | HTTP server with `ai.chat` endpoint |

Each package contains `package.json` and `tsconfig.json`. Source code scaffolding is in place.

### 2.2 v2.0 Archive Packages (`version-one/packages/`)

Archived v2.0 snapshot... no runtime imports allowed:

| Package | Path | Role |
|---------|------|------|
| `mathison-governance` | `version-one/packages/mathison-governance/` | Legacy governance implementation |
| `mathison-memory` | `version-one/packages/mathison-memory/` | Legacy memory store |
| `mathison-server` | `version-one/packages/mathison-server/` | Legacy HTTP server |
| `mathison-artifacts` | `version-one/packages/mathison-artifacts/` | Large blob storage with content addressing |
| `mathison-mesh` | `version-one/packages/mathison-mesh/` | Scheduler and orchestration |
| `mathison-cli` | `version-one/packages/mathison-cli/` | CLI interface |
| `mathison-mobile` | `version-one/packages/mathison-mobile/` | Mobile application |

### 2.3 Legacy Archive (`version-one/version-one-legacy/`)

Deeper legacy codebase including:
- `packages/mathison-kernel-mac/` ... macOS kernel
- `packages/mathison-genome/` ... Genome management
- `packages/mathison-quadratic/` ... Quadratic operations
- `packages/mathison-sdk-generator/` ... SDK generators (Python, Rust)
- `apps/mobile-app/` ... Mobile application
- `genomes/TOTK_ROOT_v1.0.0/` ... Root genome
- `sdks/python/`, `sdks/rust/` ... Generated SDKs

### 2.4 Configuration (`config/`)

| File | Role |
|------|------|
| `authority.json` | Authority configuration (principal identity, delegation scopes) |
| `governance-capsule.json` | Governance capsule (hard constraints, posture levels) |
| `keys/` | Cryptographic key material |

### 2.5 Key Specification Documents

| File | Role |
|------|------|
| `MATHISON_SEMANTIC_FORMULA.md` | Complete mathematical specification of the kernel transition function |
| `MATHISON_INTEGRITY_PROOF.md` | Formal proof sketch of system integrity under four axioms |

---

## 3. World-Engine

### 3.1 Crates (`crates/`)

Cargo workspace with `resolver = "2"`, edition 2024, MIT licensed.

| Crate | Package Name | Key Source Files | Role |
|-------|-------------|-----------------|------|
| `kernel` | `worldspace-kernel` | `src/lib.rs`, `src/world.rs` | Authoritative world state (`World` struct), entity management, simulation stepping (tick-based) |
| `persist` | `worldspace-persist` | `src/lib.rs` | Snapshot + event log, rollback, branching edits (CBOR format planned) |
| `stream` | `worldspace-stream` | `src/lib.rs` | World partition, cell streaming, LOD budgets |
| `author` | `worldspace-author` | `src/lib.rs` | Non-destructive editing, undo/redo, commit edits |
| `render` | `worldspace-render` | `src/lib.rs` | Renderer-agnostic interface (wgpu backend initially) |
| `input` | `worldspace-input` | `src/lib.rs`, `src/action.rs` | Action graph shared by Desktop and VR input modes |
| `tools` | `worldspace-tools` | `src/lib.rs` | Inspector, timeline scrubber, profiling tools |
| `common` | `worldspace-common` | `src/lib.rs`, `src/types.rs` | Shared types: `EntityId` (UUID v4), `Transform` (position/rotation/scale via glam) |

**Shared Dependencies**: uuid, glam, serde, serde_yaml, thiserror, tracing, tracing-subscriber, anyhow, clap.

### 3.2 Applications (`apps/`)

| App | Path | Key Source | Role |
|-----|------|-----------|------|
| `worldspace-desktop` | `apps/worldspace-desktop/` | `src/main.rs` | Desktop application (primary embodiment mode) |
| `worldspace-cli` | `apps/worldspace-cli/` | `src/main.rs` | CLI operations tool (`info` command) |

### 3.3 Workspace Automation (`xtask/`)

| Entry | Path | Role |
|-------|------|------|
| `xtask` | `xtask/src/main.rs` | Workspace automation (`check`, deny, doc generation) |

### 3.4 Key Data Types

```rust
// From crates/common/src/types.rs
pub struct EntityId(pub Uuid);         // Unique entity identifier (UUID v4)
pub struct Transform {
    pub position: Vec3,                // 3D position
    pub rotation: Quat,                // Quaternion rotation
    pub scale: Vec3,                   // 3D scale
}

// From crates/kernel/src/world.rs
pub struct World {
    entities: HashMap<EntityId, EntityData>,
    tick: u64,                         // Simulation tick counter
}
```

---

## 4. Convergence-Engine

### 4.1 Corpus Infrastructure

The Convergence-Engine repository primarily serves as the corpus orchestration layer:

```
corpus/
  _clones/default-user/    # Git clones of all repos
  _extracted/default-user/  # Extracted corpus data
    Origin/
    Mathison/
    World-Engine/
    Convergence-Engine/
  README_ROLLUP.md          # Consolidated README summaries
  CODE_MAP.md               # This document
  SPEC_MAP.md               # Specification catalog
  GLOSSARY.md               # Term definitions
```

---

## Cross-Repo Dependency Map

```
Origin (Knowledge + Compression + Weaving)
  |
  +-- Rust crates: seed, dpack, lfme, compress, rag, replication, originctl
  +-- Python modules: phraseweave, realityweaver, proofweave
  +-- TypeScript: build tools, Medusa UI
  |
Mathison (Governance + Intelligence Runtime)
  |
  +-- TypeScript packages: pipeline, governance, memory, adapters, model-bus, server
  +-- Formal: semantic formula, integrity proof, ONE_PATH_LAW
  |
World-Engine (3D World Simulation)
  |
  +-- Rust crates: kernel, persist, stream, author, render, input, tools, common
  +-- Rust apps: worldspace-desktop, worldspace-cli
  |
Convergence-Engine (Orchestration)
  |
  +-- corpus/ (extracted knowledge from all repos)
```
