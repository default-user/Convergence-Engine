# TODO From Corpus

Items that need further corpus material or human resolution.

## Blocked Repos

- [ ] **RealityWeaver**: Repository not authorized via proxy or direct HTTPS.
  Remediation: Connect GitHub account with repo read access, or provide a PAT.
  This may contain additional TG0 authoritative material.

## Missing Corpus Citations

- [ ] Denotum formal specification: Origin repo contains `denotum.seed.yaml` but a
  full formal spec for the denotum type system may exist in RealityWeaver.
- [ ] LFME compression spec: Origin repo has `lfme_core` crate but the full
  specification for the compression format needs verification.
- [ ] Stangraphics / SGS: Referenced in Origin glossary but no formal spec
  found in accessible corpus.

## Conflict Notes

- No authoritative conflicts detected across TG0 repos.
- Mathison and World-Engine use complementary architectures (TypeScript governance
  transport vs. Rust world simulation) with no overlapping invariant claims.

## External Standards (TG2)

- [ ] No external standards URLs are currently allowlisted in TG2.
  If external specs (e.g., W3C, IETF) should inform the engine, add them
  to the TG2 `allowed_urls` list.
