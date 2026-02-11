# Corpus License Audit

**Date of check:** 2026-02-11
**Audited by:** Convergence-Engine corpus ingestion pipeline

---

## Summary

All cloned repositories carry the MIT license, which is on the allowed list.
One repository (RealityWeaver) was blocked at the discovery stage and was never cloned.

---

## License Status by Repository

| Repository          | Trust Group | License File Location             | License Type | Allowed | Status  |
|---------------------|-------------|-----------------------------------|--------------|---------|---------|
| Origin              | TG0         | `origin/LICENSE`                  | MIT          | Yes     | PASS    |
| Mathison            | TG0         | `LICENSE`                         | MIT          | Yes     | PASS    |
| World-Engine        | TG0         | `LICENSE`                         | MIT          | Yes     | PASS    |
| Convergence-Engine  | TG1         | `LICENSE`                         | MIT          | Yes     | PASS    |
| RealityWeaver       | n/a         | n/a (not cloned)                  | n/a          | n/a     | BLOCKED |

---

## Trust Group Policies Applied

### TG0 (Origin, Mathison, World-Engine)

- **Allowed licenses:** MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Unlicense
- **allow_if_missing:** true
- If no license file is found, the repo is still permitted for ingestion.

### TG1 (Convergence-Engine)

- **Allowed licenses:** MIT, Apache-2.0, BSD-2-Clause, BSD-3-Clause, ISC, Unlicense
- **allow_if_missing:** false
- A license file **must** be present and must match the allowed list, or the repo is blocked.

---

## Notes

- **RealityWeaver** was blocked at the discovery phase and was never cloned into the corpus.
  It does not appear in the clones directory and was not evaluated for licensing.
- All four cloned repositories were found to contain a standard MIT license with no modifications
  beyond the copyright holder and year.
- Origin's license file is located at `origin/LICENSE` (one level below root) rather than the
  repository root. All other repos have their license file at the root.

---

## Allowed License Reference

The following SPDX identifiers are permitted for corpus ingestion:

- `MIT`
- `Apache-2.0`
- `BSD-2-Clause`
- `BSD-3-Clause`
- `ISC`
- `Unlicense`

Any repository with a license not on this list, or (for TG1+) with no license file at all,
will be blocked from ingestion.
