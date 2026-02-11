# Corpus Glossary

Key terms and their definitions as found across the extracted corpus.

---

## Core Intelligence Terms

### Oracle
An intelligence system that answers questions across domains. In this corpus, models are treated as "powerful untrusted oracles"... capable but requiring governance wrapping. QED is the named Oracle instance designed to answer questions via HyperStanGraph understanding. The term evokes the classical meaning of an authoritative answer-source, but the corpus explicitly does not claim omniscience.

**Sources**: `Origin/origin/docs/06_qed.md`, `Mathison/README.md`

### Convergence
The broader vision of integrating Origin (knowledge), Mathison (governance runtime), and World-Engine (3D simulation) into a unified system. The Convergence-Engine repository serves as the orchestration point where these projects meet.

**Sources**: `Convergence-Engine/README.md`, corpus structure

### OI (Ongoing Intelligence)
A structured, governed, thread-tending system that maintains partitioned state and commitments across concurrent threads under an explicit authority model. OI is not a chatbot or a stateless API... it maintains continuity, tracks commitments, and operates within explicit governance. Key properties include: thread model (unique thread_id, namespace isolation, state machine), partitioned namespaces, single-principal authority, commitment ledger, append-only event log, and CIF/CDI boundaries.

**Sources**: `Mathison/version-one/docs/OI_DEFINITION.md`, `Origin/denotum.seed.yaml`

### 2I (Integrated Intelligence)
The top-level concept in the Denotum nesting spine. Defined as "a unified, governed stack that composes neuro-symbolic cognition, structural synthesis, and ongoing/partitioned continuity." Integration is not fusion... it is governed composition. The nesting spine is: 2I, NSCE, GSI, Stangraphics, SGS, OI.

**Sources**: `Origin/denotum.seed.yaml`

---

## Governance Terms

### Kati
From Te Reo Maori: "to block, stop, shut." An architecture pattern focused on governance and stop-wins... knowing when to stop, how to bound operations, and maintaining safe, clear, anti-mumbo operation. Core principles: bounded (explicit limits), observable (auditable state), stoppable (safe halt), clear (no undefined terms), versioned (v1, v2). Kati integrates with MCL (control language) and CIF/CDI (boundaries).

**Sources**: `Origin/origin/docs/07_kati.md`, `Origin/origin/knowledge/packs/c0009_kati_architecture/`

### Stop-Wins
The principle that knowing when to stop is a feature, not a limitation. "Define what 'winning' means before starting, define what 'too far' looks like, build in stop mechanisms, and celebrate stopping at the right time." In the denotum.seed.yaml axiom A2: "Consent+stop overrides velocity; if conflict, halt or degrade."

**Sources**: `Origin/denotum.seed.yaml` (axiom A2_StopWins), `Origin/origin/docs/07_kati.md`

### Fail-Closed
The principle that uncertainty, missing governance, or missing evidence results in denial or degradation to a safe mode... never assumption of safety. Axiom A3 in the denotum seed: "Uncertainty, missing governance, or missing evidence, deny or degrade to a safe mode." In Mathison, this means: missing capsule = deny, invalid capsule = deny, expired capsule = deny, stale capsule = deny high-risk/allow low-risk with warning.

**Sources**: `Origin/denotum.seed.yaml` (axiom A3_FailClosed), `Mathison/README.md`, `Mathison/MATHISON_SEMANTIC_FORMULA.md`

### CIF (Context Integrity Firewall)
The input validation and sanitization layer in the governance pipeline. CIF performs: schema validation, size limit enforcement, injection/taint detection, data sensitivity labeling, consent verification, and request sanitization. All external input must pass through CIF before processing.

**Sources**: `Mathison/docs/specs/ONE_PATH_LAW.md`, `Mathison/version-one/docs/OI_DEFINITION.md`

### CDI (Conscience Decision Interface)
The governance decision layer that makes ALLOW/DENY/DEGRADE decisions. CDI operates twice in the pipeline: pre-action (check policy, issue capability tokens) and post-action (verify output, apply redaction). CDI enforces the degradation ladder based on capsule state and risk class.

**Sources**: `Mathison/docs/specs/ONE_PATH_LAW.md`, `Mathison/version-one/docs/OI_DEFINITION.md`

### One-Path-Law
The foundational invariant of the Mathison governance system: "All requests MUST flow through the single governed pipeline: CIF_INGRESS, CDI_DECIDE, HANDLER, CDI_DECIDE, CIF_EGRESS. There are no exceptions, no bypasses, and no alternative paths." Enforced via branded types (unique symbols that can only be constructed by the previous pipeline stage) and runtime checks.

**Sources**: `Mathison/docs/specs/ONE_PATH_LAW.md`, `Mathison/MATHISON_SEMANTIC_FORMULA.md`

### Trust Group
A governance boundary within which entities share trust relationships. In the Mathison architecture, trust is rooted in the principal (single authority) and flows through the authority capsule, governance capsule, and capability tokens. Cross-namespace operations require explicit governance rules signed by the principal.

**Sources**: `Mathison/version-one/docs/OI_DEFINITION.md`, `Mathison/README.md`

### Anti-Hive
Axiom A5 in the denotum seed: "No cross-agent/mesh escalation without explicit envelopes and allowed-consumer checks." This prevents unconstrained swarm behavior. In Mathison, this manifests as strict per-OI namespace boundaries... no hive mind. All memory operations are namespaced, and cross-namespace access without explicit envelope is denied.

**Sources**: `Origin/denotum.seed.yaml` (axiom A5_AntiHive), `Mathison/README.md`

### CPACK
Canonical Pack... the unit of knowledge distribution in ORIGIN. Each CPACK (C0001 through C0023) contains a `pack.yaml` (metadata, relationships, maturity, falsifiers) and `content.mdx` (fractal documentation at multiple levels). CPACKs progress through maturity lanes: Draft, Active, Release.

**Sources**: `Origin/origin/README.md`, `Origin/origin/knowledge/packs/`

---

## Knowledge and Meaning Terms

### Denotum
A branching fractalised tree structure from conceptualisation at root. Denotum is the meaning-compression architecture of ORIGIN... it compresses meaning into structured trees that can be expanded via Fractal Unfurling. Properties: lossless compression, structural preservation, composability, self-similarity, coherence inheritance. Denotum is the inverse of Fractal Unfurling: `F(D(m)) = m` (expansion recovers meaning).

**Sources**: `Origin/origin/docs/14_denotum_fractal_tree.md`, `Origin/origin/knowledge/packs/c0012_denotum/`

### Stangraphics
Stan Geometry + HyperStanGraphs... a discipline/toolkit for representing learning/meaning difficulty and trajectories as geometry and graphs. Primitives include: Stan (unit of interpretive requirement), Profile (vector of required stans across domains), Distance (difficulty gap between learner and concept profiles), Field (local gradients), HyperStanGraph (graph with weighted edges = stans; curvature indicates compounding difficulty).

**Sources**: `Origin/denotum.seed.yaml`, `Origin/origin/knowledge/packs/c0011_stangraphics/`

### SGS (Structural Generative Synthesis)
Governed generation of inspectable structures (beams/lattices/plans) rather than unconstrained agentic sprawl. Non-goals include unbounded agent autonomy and rhetorical completeness. Outputs: definitions, minimal implementable specs, test plans + falsifiers, proof sketches with explicit blockers, checklists and audits. Governance gates require pinned definitions, tests/falsifiers present, and confusable-alternative probes performed.

**Sources**: `Origin/denotum.seed.yaml`

### MCL (Meta Control Language)
A conceptual language for describing meta-control over branched execution stacks. When MCL binds meta-control, it can resemble consciousness-like control in bots. MCL provides vocabulary for systems with: awareness of own execution state, control over control mechanisms, ability to reflect and modify behavior. Core constructs: Context, Control Policy, Meta-Policy, Ethical Binding.

**Sources**: `Origin/origin/docs/04_mcl_spec.md`, `Origin/origin/knowledge/packs/c0002_meta_control_language/`

### QED
Named Oracle instance evoking "quod erat demonstrandum" (that which was to be demonstrated). Designed to answer questions via HyperStanGraph understanding/utilization. Includes user dependency protection, Authority.nz integration, and 5W1H-of-5W1H internal understanding targets. QED does not claim actual omniscience... capabilities are aspirational with falsifiers.

**Sources**: `Origin/origin/docs/06_qed.md`, `Origin/origin/knowledge/packs/c0008_qed_oracle/`

### O2C
An "ark/arc capsule for all time"... a complete archive containing narrative, ethical roots, and system blueprints. Operates at two levels: O2C Ultimate Archive (complete, authoritative, technical) and O2C for Dummies (accessible, narrative, entry-point). Ark = vessel preserving knowledge through time; Arc = trajectory of understanding from novice to expert.

**Sources**: `Origin/origin/docs/05_o2c.md`, `Origin/origin/knowledge/packs/c0007_o2c/`

### LFME (Compression Engine)
The LFME compression engine... a meaning-compression system implemented as the `lfme_core` Rust crate. Contains modules for Denotum representation, canonical form handling, parsing, and validation. Part of the `origin_orgasystem_utils` workspace.

**Sources**: `Origin/origin/knowledge/packs/c0021_lfme_compression_engine/`, `Origin/origin/utils/origin_orgasystem_utils/crates/lfme_core/`

### Medusa
A UI pattern where a central hub ("head") fans out into multiple exploration tendrils ("snakes"). Each tendril provides a different view of the same corpus: atlas, graph, timeline, build-spec, tests, exports. Used in ORIGIN as the primary navigation metaphor. Also describes the overall repository architecture: hub + tendrils for knowledge exploration.

**Sources**: `Origin/origin/docs/08_medusa_interface.md`, `Origin/origin/README.md`

---

## Neuro-Symbolic Terms

### NSCE (Neuro-Symbolic Cognition Engine)
The binding layer between pattern inference and explicit meaning-bearing structures. Operates on a two-channel model: Channel P (pattern channel... LLM-style priors, heuristics, intuition) and Channel S (symbol channel... definitions, proofs, code, checks). Binding rule: any meaning-bearing commitment must be represented in Channel S. Core mechanisms: canonicalization, grounding, reversibility, provenance.

**Sources**: `Origin/denotum.seed.yaml`

### GSI (Governed Structural Intelligence)
SGS + explicit governance + fail-closed enforcement. Intelligence that is constrained by explicit governance, auditability, and fail-closed posture. Enforcers include STOP_WINS, FAIL_CLOSED, and audit_required. Control surfaces: posture level (L0...L3), allowed operators whitelist, evidence requirement toggles, export redaction.

**Sources**: `Origin/denotum.seed.yaml`

---

## Compression and Weaving Terms

### PhraseWeave
A reversible byte transformation system using dictionary-based encoding. Core invariant: `unweave(weave(x)) == x` for all valid inputs. Features the PWV1 (woven byte stream) and PWDC (binary dictionary) formats. Token types: LITERAL (single byte), STAN (dictionary entry reference), PHRASE (multi-Stan phrase), REPEAT (repeat previous expansion). Fully deterministic... no RNG, no timestamps.

**Sources**: `Origin/origin/modules/phraseweave/README.md`, `Origin/origin/docs/specs/PWV1_WOVEN_FORMAT.md`

### RealityWeaver
A block-based compression container with adaptive codec racing. Core invariant: `decompress(compress(x)) == x`. Features the RWV1 container format with per-block codec selection through competitive encoding. Branches: zlib, MO+zlib (middle-out dictionary rewrite), bz2, lzma. The race compressor runs multiple codecs in parallel and picks the smallest result. Fully deterministic.

**Sources**: `Origin/origin/modules/realityweaver/README.md`, `Origin/origin/docs/specs/RWV1_CONTAINER.md`

---

## World-Engine Terms

### Holodeck
The vision of an immersive system where users experience environments from within (first-person) while maintaining access to external views (God's-eye/player UI). The canonical example: playing Pac-Man AS Pac-Man on a holodeck, with a hovering map view available. Bridges immersion, oversight, and control. Contains a serious build spec underneath the playful framing.

**Sources**: `Origin/origin/docs/03_holodeck_spec.md`, `Origin/origin/knowledge/packs/c0001_holodeck_vision/`

### World Kernel
The authoritative world state in World-Engine. The `World` struct (in `crates/kernel/src/world.rs`) owns all entities and the simulation tick. All mutations go through explicit operations... renderers, persistence, and authoring tools derive from it but never mutate it directly. The kernel enforces deterministic simulation stepping.

**Sources**: `World-Engine/crates/kernel/src/world.rs`, `World-Engine/docs/md/ADR/0001-architecture.md`

### EntityId
A unique identifier for an entity in the World-Engine world. Implemented as a newtype wrapper around UUID v4: `pub struct EntityId(pub Uuid)`. Each entity is guaranteed unique via `Uuid::new_v4()`.

**Sources**: `World-Engine/crates/common/src/types.rs`

### Transform
Spatial transform in World-Engine: position (Vec3), rotation (Quat/quaternion), and scale (Vec3). Default is identity: position at origin, identity rotation, unit scale. Built on the `glam` math library.

**Sources**: `World-Engine/crates/common/src/types.rs`

---

## System Architecture Terms

### Capability Token
A scoped, time-limited permission granted by CDI during action check. Structure: token_id, capability_type (model_invocation, tool_execution, file_write, etc.), scope (allowed operations), TTL, issued/expires timestamps, posture bounds, workspace bounds, namespace_id, principal_id, cryptographic digest. Tokens are the only way to authorize side effects in Mathison. STOP revokes all outstanding tokens immediately.

**Sources**: `Mathison/MATHISON_SEMANTIC_FORMULA.md`, `Mathison/docs/specs/ONE_PATH_LAW.md`

### Governance Capsule
A container for hard constraints, posture levels, and the gate pipeline configuration. Capsule status determines the degradation ladder: VALID (allow all), STALE (allow low-risk, deny medium/high), MISSING (allow read-only, deny everything else). Capsule management is handled by `@mathison/governance`.

**Sources**: `Mathison/README.md`, `Mathison/docs/specs/ONE_PATH_LAW.md`

### Posture Level
A safety constraint level in Mathison ranging from P0 (read-only, no tool calls, no file writes) through P4 (enhanced conformance probes, strict leak budget, maximum audit). Each level has explicit allowed_operations, tool_calls, file_writes, and execution permissions. Lower posture = more restrictive.

**Sources**: `Mathison/MATHISON_SEMANTIC_FORMULA.md`

### Model Bus
The v2.2 architecture for governed access to external AI model APIs. Ensures all model calls flow through governed handlers with capability tokens. Contains adapters for OpenAI, Anthropic, and local/mock models. The no-bypass rule prevents direct vendor SDK imports anywhere else in the codebase, enforced via CI tests.

**Sources**: `Mathison/docs/specs/v2.2-model-bus.md`, `Mathison/docs/specs/v2.2-no-bypass-enforcement.md`

### Orgasystem
A system-of-systems pattern described in Origin. The `origin_orgasystem_utils` Rust workspace implements utility crates that serve the broader Orgasystem concept... composable, governed subsystems working together.

**Sources**: `Origin/origin/knowledge/packs/c0017_orgasystem/`, `Origin/origin/utils/origin_orgasystem_utils/`
