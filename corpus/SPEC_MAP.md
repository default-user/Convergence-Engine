# Corpus Specification Map

A catalog of all specifications, architecture documents, and formal documents found across the corpus.

---

## 1. Origin

### 1.1 Fractal Documentation (`origin/docs/`)

| Path | Description |
|------|-------------|
| `docs/00_dedication.md` | Dedication and purpose statement for the ORIGIN repository |
| `docs/01_origin_overview.md` | Top-level overview of the ORIGIN system and its goals |
| `docs/02_corpus_map.md` | Map of the corpus structure and navigation guide |
| `docs/03_holodeck_spec.md` | Holodeck Vision specification... immersive system with first-person and God's-eye views |
| `docs/04_mcl_spec.md` | Meta Control Language specification... conceptual language for meta-control over branched execution |
| `docs/05_o2c.md` | O2C (Ultimate Archive + Dummie's Guide)... ark/arc capsule for all time |
| `docs/06_qed.md` | QED Oracle specification... question-answering system via HyperStanGraph |
| `docs/07_kati.md` | Kati Architecture specification... governance, stop-wins, bounded operation |
| `docs/08_medusa_interface.md` | Medusa Interface specification... hub-and-tendril UI pattern |
| `docs/09_privacy_boundary.md` | Privacy Boundary specification and PII handling rules |
| `docs/10_language_kits.md` | Language implementation kits documentation (15 languages) |
| `docs/11_release_and_export.md` | Release and export mechanisms (public export, per-concept archives, combined archives) |
| `docs/12_roadmap.md` | Project roadmap and milestone planning |
| `docs/13_rationalized_unknowns.md` | Rationalization of previously unknown items derived from corpus analysis |
| `docs/14_denotum_fractal_tree.md` | Denotum as a branching fractalised tree from conceptualisation at root |
| `docs/15_roundtree_architecture.md` | Roundtree architecture documentation |
| `docs/16_bubble_ledger.md` | Bubble Ledger specification |
| `docs/17_deterministic_build_spec.md` | Deterministic build system specification |
| `docs/18_conformance_suite_guide.md` | Conformance test suite guide |
| `docs/THINKING_WITHOUT_MODELS.md` | Exploration of deterministic intelligence without LLM dependency |

### 1.2 Format Specifications (`origin/docs/specs/`)

| Path | Description |
|------|-------------|
| `docs/specs/PWDC_DICTIONARY_FORMAT.md` | PWDC binary dictionary format for PhraseWeave... header layout, entry format, canonical ID computation |
| `docs/specs/PWK_RULESET_v1.md` | PWK_ND_PROP_EQ_v1 proof ruleset for ProofWeave... natural deduction with propositional logic and equality |
| `docs/specs/PWOF_v1.md` | PWOF (ProofWeave Object Format)... canonical JSON format for representing formal proofs |
| `docs/specs/PWV1_WOVEN_FORMAT.md` | PWV1 woven byte stream format specification for PhraseWeave |
| `docs/specs/RWV1_CONTAINER.md` | RWV1 block-based compression container with per-block codec selection through competitive encoding |
| `docs/specs/RWV_VIDEO_V1.md` | RWV-VIDEO-V1 video container format with decision provenance for audit and re-weaving |

### 1.3 OI-FAR Documentation (`origin/docs/oi_far/`)

| Path | Description |
|------|-------------|
| `docs/oi_far/architecture.md` | OI-FAR (Ongoing-Intelligence Frontier Approximation Runtime) architecture... deterministic intelligence without LLMs |
| `docs/oi_far/adding_knowledge.md` | Guide for adding knowledge to the OI-FAR system |
| `docs/oi_far/determinism.md` | Determinism guarantees in the OI-FAR system |
| `docs/oi_far/running_evals.md` | Guide for running evaluations against the OI-FAR system |

### 1.4 Knowledge Packs (`origin/knowledge/packs/`)

Each pack contains `pack.yaml` (metadata, relationships, falsifiers) and `content.mdx` (fractal content).

| Pack ID | Path | Description |
|---------|------|-------------|
| C0001 | `knowledge/packs/c0001_holodeck_vision/` | Holodeck Vision Seed... immersive system specification |
| C0002 | `knowledge/packs/c0002_meta_control_language/` | Meta Control Language (MCL)... meta-control over branched execution |
| C0003 | `knowledge/packs/c0003_fractal_unfurling/` | Fractal Unfurling... progressive expansion of compressed meaning |
| C0004 | `knowledge/packs/c0004_medusa_interface/` | Medusa Interface... hub-and-tendril UI pattern |
| C0005 | `knowledge/packs/c0005_attribution_ip_map/` | Attribution and IP Map... authorship and intellectual property tracking |
| C0006 | `knowledge/packs/c0006_privacy_boundary/` | Privacy Boundary... PII protection and data handling |
| C0007 | `knowledge/packs/c0007_o2c/` | O2C... ultimate archive and accessible guide |
| C0008 | `knowledge/packs/c0008_qed_oracle/` | QED Oracle... question-answering via HyperStanGraph |
| C0009 | `knowledge/packs/c0009_kati_architecture/` | Kati Architecture... governance, stop-wins, bounded operation |
| C0010 | `knowledge/packs/c0010_h_haiku_oi/` | H / Haiku-Based OI... haiku-metaphor integration |
| C0011 | `knowledge/packs/c0011_stangraphics/` | Stangraphics... Stan Geometry + HyperStanGraphs |
| C0012 | `knowledge/packs/c0012_denotum/` | Denotum... meaning-compression fractal tree structure |
| C0013 | `knowledge/packs/c0013_cif_cdi/` | CIF/CDI Disambiguation... Context Integrity Firewall and Conscience Decision Interface |
| C0014 | `knowledge/packs/c0014_authority_nz/` | Authority.nz Anchoring... verification and trust anchoring |
| C0015 | `knowledge/packs/c0015_anti_mumbo_filter/` | Anti-Mumbo Filter... clarity enforcement, undefined term detection |
| C0016 | `knowledge/packs/c0016_pacman_bifurcation/` | Pac-Man Bifurcation... holodeck scenario and game integration |
| C0017 | `knowledge/packs/c0017_orgasystem/` | Orgasystem... system-of-systems pattern |
| C0018 | `knowledge/packs/c0018_mrc/` | MRC... sibling compression to Denotum |
| C0019 | `knowledge/packs/c0019_archive_terminals/` | Archive as Downloadable Terms... portable knowledge distribution |
| C0020 | `knowledge/packs/c0020_dedication_maturity/` | Dedication to Maturity Lane... pack lifecycle management |
| C0021 | `knowledge/packs/c0021_lfme_compression_engine/` | LFME Compression Engine... meaning compression system |
| C0022 | `knowledge/packs/c0022_lifeblood_cathedral/` | Lifeblood-Cathedral Gateway... architectural metaphor |
| C0023 | `knowledge/packs/c0023_github_spider/` | GitHub Spider Integration... repository exploration |

### 1.5 Denotum Seed

| Path | Description |
|------|-------------|
| `denotum.seed.yaml` | Root Denotum seed file... defines the 2I nesting spine (2I, NSCE, GSI, Stangraphics, SGS, OI), glossary, axioms, and posture ladder |

---

## 2. Mathison

### 2.1 v2.2 Specifications (`docs/specs/`)

| Path | Description |
|------|-------------|
| `docs/specs/ONE_PATH_LAW.md` | ONE_PATH_LAW specification... foundational invariant requiring all requests to flow through the five-stage governed pipeline |
| `docs/specs/v2.2-model-bus.md` | Model Bus specification... governed access to external AI model APIs via capability tokens |
| `docs/specs/v2.2-no-bypass-enforcement.md` | No-Bypass enforcement... CI tests preventing direct vendor SDK imports outside model-bus |
| `docs/specs/v2.2-provenance-and-logging.md` | Provenance and logging... comprehensive audit trail for all model invocations |
| `docs/specs/GOVERNANCE_ASIC_SPECIFICATION_v1.0.md` | Governance ASIC specification... hardware acceleration platform for governance (defensive publication) |
| `docs/specs/GOVERNANCE_ASIC_PATENT_STRATEGY.md` | Patent strategy analysis for the Governance ASIC... defensive publication as prior art |
| `docs/specs/MATHISON_ORACLE_OI_MONOLITH_v1.1.0.yaml` | Crystal specification v1.1.0... monolithic OI definition with governance gates and invariants |
| `docs/specs/MATHISON_ORACLE_OI_MONOLITH_v1.2.0.yaml` | Crystal specification v1.2.0... adds formal equation (transition function), router, composer, ensemble/debate hardening |

### 2.2 Top-Level Formal Documents

| Path | Description |
|------|-------------|
| `MATHISON_SEMANTIC_FORMULA.md` | Complete mathematical specification of the Mathison kernel transition function, system state decomposition, capability token algebra, posture levels, and all four governing axioms |
| `MATHISON_INTEGRITY_PROOF.md` | Formal proof sketch of system integrity... proves no unauthorized side effects, no governance bypass, tamper detection, and user revocation supremacy under threat model |

### 2.3 Architecture Documents (`docs/`)

| Path | Description |
|------|-------------|
| `docs/ARCHITECTURE.md` | System architecture overview for Mathison v2.2 |
| `docs/CHANGELOG.md` | Version changelog |
| `docs/CRYSTAL_ROADMAP.md` | Roadmap for crystal specification evolution |
| `docs/HARDWARE_OPTIMIZATION_ANALYSIS.md` | Hardware optimization analysis |
| `docs/roadmap.md` | General project roadmap |

### 2.4 v2.0 Archive Docs (`version-one/docs/`)

| Path | Description |
|------|-------------|
| `version-one/docs/ARCHITECTURE.md` | v2.0 architecture documentation |
| `version-one/docs/OI_DEFINITION.md` | Formal OI (Ongoing Intelligence) definition... thread model, namespace partitioning, authority model, commitment ledger, event log, CIF/CDI boundaries |
| `version-one/docs/WHY.md` | Motivation document for Mathison |

---

## 3. World-Engine

### 3.1 Architecture Decisions (`docs/ad/`)

| Path | Description |
|------|-------------|
| `docs/ad/MIGRATION_SERDE_CBOR.md` | Migration record... removed unmaintained serde_cbor dependency (RUSTSEC-2021-0127) |
| `docs/ad/RESUME_NEXT.md` | Template for capturing cargo-deny failure output |
| `docs/ad/RISK_ACCEPTANCE.md` | Risk acceptance ledger... documents resolved security advisories |
| `docs/ad/RUN_STATE.md` | Architecture Document run state tracker (current phase, branch, PR status) |

### 3.2 Architecture Decision Records (`docs/md/ADR/`)

| Path | Description |
|------|-------------|
| `docs/md/ADR/0001-architecture.md` | ADR 0001: One kernel, two embodiment modes... single world kernel with desktop primary and VR optional |

### 3.3 Markdown Documentation (`docs/md/`)

| Path | Description |
|------|-------------|
| `docs/md/CHANGELOG.md` | Version changelog for World-Engine |
| `docs/md/postdoc-writeup.md` | Post-documentation writeup |
| `docs/md/receipts/` | Milestone receipt documents |

### 3.4 MDX Documentation Site (`docs/mdx/`)

| Path | Description |
|------|-------------|
| `docs/mdx/index.mdx` | Documentation site index |
| `docs/mdx/architecture.mdx` | Architecture overview |
| `docs/mdx/kernel.mdx` | World kernel documentation |
| `docs/mdx/persistence.mdx` | Persistence layer documentation |
| `docs/mdx/streaming.mdx` | World streaming and LOD documentation |
| `docs/mdx/authoring.mdx` | In-world authoring documentation |
| `docs/mdx/rendering.mdx` | Renderer interface documentation |
| `docs/mdx/vr.mdx` | VR embodiment mode documentation |
| `docs/mdx/benchmarks.mdx` | Performance benchmarks |
| `docs/mdx/security-and-integrity.mdx` | Security and data integrity documentation |

---

## 4. Convergence-Engine

The Convergence-Engine repository is primarily the orchestration layer. No standalone specifications were found in its extracted content beyond the root README.

---

## Specification Count Summary

| Repository | Specs/Docs Count |
|------------|-----------------|
| Origin | 6 format specs + 19 fractal docs + 4 OI-FAR docs + 23 knowledge packs + 1 seed = **53** |
| Mathison | 8 v2.2 specs + 2 formal proofs + 5 architecture docs + 3 v2.0 docs = **18** |
| World-Engine | 4 architecture decisions + 1 ADR + 10 MDX docs + 3 markdown docs = **18** |
| **Total** | **89** |
