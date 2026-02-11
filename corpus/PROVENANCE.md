# Corpus Provenance Record

| Field | Value |
|---|---|
| Generation date | 2026-02-11 |
| Tool | Claude Code spider ingest (AD v1.3) |

## Repositories Ingested

| Repository | Commit | Trust Group | License | Status |
|---|---|---|---|---|
| default-user/Origin | 1b4e5cf... | TG0_SELF_AUTHORITATIVE | MIT | Extracted |
| default-user/Mathison | 624dd9e... | TG0_SELF_AUTHORITATIVE | MIT | Extracted |
| default-user/World-Engine | 404818e... | TG0_SELF_AUTHORITATIVE | MIT | Extracted |
| default-user/Convergence-Engine | 1600474... | TG1_SELF_REFERENCE | MIT | Extracted |

## Blocked Repositories

- **default-user/RealityWeaver** could not be accessed. The repository was
  unreachable during the ingest run and no files were extracted.

## Trust Group Policy

- **TG0_SELF_AUTHORITATIVE**: Core specs and governance doctrine, highest
  authority. May define core invariants, governance rules, format specs. May
  modify convergence-engine specs and module registry.
- **TG1_SELF_REFERENCE**: Reference-only. May inform docs, examples,
  non-normative commentary.
- **TG2_EXTERNAL_STANDARDS**: No external URLs were ingested.
- **TG3_PERSONAL_ALLOWLIST**: No personal materials were ingested.

## Secret Scan

0 files quarantined. 48 false-positive pattern hits were detected and cleared.

## Personal Data Guard

No personal data files were found requiring quarantine. The `_allow_personal`
directory exists but is empty.

## File Extraction Summary

| Repository | Files Extracted |
|---|---|
| Origin | 212 |
| Mathison | 212 |
| World-Engine | 50 |
| Convergence-Engine | 1 |
| **Total** | **475** |
