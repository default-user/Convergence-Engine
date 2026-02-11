# Module Registry

Each module in the convergence engine follows a strict contract: purpose, inputs,
outputs, invariants, failure modes, tests, and pack outputs.

## Crates

### convergence-denotum-core

- **Purpose:** Semantic primitives and data structures for convergence operations
- **Inputs:** Term strings, definition text, provenance records
- **Outputs:** `Denotum` instances with identity, definition, and provenance
- **Invariants:** Every denotum has a unique ID; definitions are immutable once published
- **Failure modes:** `DenotumError::NotFound`, `DenotumError::Duplicate`
- **Tests:** Roundtrip serialization, provenance attachment, ID generation
- **Pack outputs:** Denotum registry for glossary generation

### convergence-cpack

- **Purpose:** CPACK-MACRO/1.0 parser, validator, and layer resolution
- **Inputs:** Raw CPACK text (must begin with "CPACK-MACRO/1.0")
- **Outputs:** Parsed `Cpack` structs with typed layers and rules
- **Invariants:** Invalid layers cause fail-closed; missing magic string rejected
- **Failure modes:** `ParseError::MissingMagic`, `ParseError::InvalidLayer`, `ParseError::Yaml`
- **Tests:** Valid parse, invalid layer rejection, missing magic rejection, priority ordering
- **Pack outputs:** Resolved CPACK configurations for pipeline stages

### convergence-governance

- **Purpose:** Trust groups, fail-closed enforcement, stop-wins
- **Inputs:** Repo names, trust group definitions, license data
- **Outputs:** `GovernanceDecision::Allow` or `GovernanceDecision::Deny`
- **Invariants:** Fail-closed on missing trust group; stop-wins halts immediately
- **Failure modes:** `GovernanceError::StopWins`, `GovernanceError::FailClosed`
- **Tests:** Stop-wins halt, fail-closed deny, authoritative allow, license checks
- **Pack outputs:** Trust group assignments for corpus index

### convergence-corpus

- **Purpose:** Corpus management, indexing, and provenance tracking
- **Inputs:** Repo metadata, file paths, sha256 hashes
- **Outputs:** `CorpusIndex` with repos, files, quarantined entries
- **Invariants:** Every file has sha256; quarantined files excluded from synthesis
- **Failure modes:** Index build failures, missing commit hashes
- **Tests:** Add repo, file entry creation, quarantine exclusion, serialization
- **Pack outputs:** CORPUS_INDEX.yaml

### convergence-pipeline

- **Purpose:** Governed processing stages for convergence operations
- **Inputs:** Pipeline stages, context with stop-wins flag
- **Outputs:** `PipelineResult` with completed stages and artifacts
- **Invariants:** Stop-wins checked before each stage; fail-closed on error
- **Failure modes:** `PipelineError::StopWins`, `PipelineError::StageFailure`
- **Tests:** Full pipeline run, stop-wins halt, stage failure propagation
- **Pack outputs:** Pipeline execution artifacts

### convergence-model-bus

- **Purpose:** Governed model invocation with capability tokens
- **Inputs:** `ModelRequest` with model ID, input, and capability token
- **Outputs:** `ModelResponse` with output and provenance record
- **Invariants:** Expired tokens rejected; provenance recorded for every call
- **Failure modes:** `ModelError::TokenExpired`, `ModelError::InvalidCapability`
- **Tests:** Valid token allows, expired token rejects, provenance recorded
- **Pack outputs:** Model invocation audit trail

### convergence-pack

- **Purpose:** Pack assembly and management
- **Inputs:** CPACK files from disk, layer definitions
- **Outputs:** `PackBundle` with priority-sorted layers
- **Invariants:** Layers sorted by priority; invalid CPACKs cause fail-closed
- **Failure modes:** `PackError::LoadFailed`, `PackError::InvalidCpack`, `PackError::Empty`
- **Tests:** Priority sorting, merge order verification
- **Pack outputs:** Assembled convergence packs
