# Corpus

The corpus is the provenance-tracked source material from which the convergence
engine is derived. All code, docs, and specs cite corpus paths and commit hashes.

## Structure

```
corpus/
  _clones/          # Shallow clones of source repos
  _extracted/       # Files extracted for synthesis
  _quarantine/      # Files excluded due to secret/personal data hits
  _allow_personal/  # Explicitly allowlisted personal materials
  CORPUS_INDEX.yaml # Master index with sha256 hashes
  PROVENANCE.md     # Provenance decisions and audit trail
  LICENSING.md      # Per-repo license outcomes
  QUARANTINE_REPORT.md
  README_ROLLUP.md
  CODE_MAP.md
  SPEC_MAP.md
  GLOSSARY.md
  REPO_LIST.txt
```

## Trust Groups

Sources are assigned to trust groups that govern their authority:

| Group | Level | May Define | May Modify | May Inform |
|-------|-------|-----------|------------|------------|
| TG0_SELF_AUTHORITATIVE | Authoritative | Core invariants, governance | Specs, module registry | Everything |
| TG1_SELF_REFERENCE | Reference only | Nothing | Nothing | Docs, examples |
| TG2_EXTERNAL_STANDARDS | Reference only | Nothing | Nothing | Docs, compatibility |
| TG3_PERSONAL_ALLOWLIST | Restricted | Nothing | Nothing | Care-mode docs |

## Ingested Repos

| Repo | Trust Group | Commit | License | Status |
|------|-------------|--------|---------|--------|
| default-user/Origin | TG0 | 1b4e5cf | MIT | Extracted |
| default-user/Mathison | TG0 | 624dd9e | MIT | Extracted |
| default-user/World-Engine | TG0 | 404818e | MIT | Extracted |
| default-user/Convergence-Engine | TG1 | 1600474 | MIT | Extracted |
| default-user/RealityWeaver | - | - | - | Blocked (auth required) |

## Integrity

- Every extracted file has a sha256 hash in CORPUS_INDEX.yaml
- Every repo is pinned to an exact commit hash
- Quarantined files are excluded from synthesis
- Secret scan covers: private keys, API keys, tokens, passwords
