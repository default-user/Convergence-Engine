# CPACK-MACRO/1.0 Specification

## Overview

A CPACK (Convergence Pack) is a structured configuration unit that encodes rules,
scope, and routing for the convergence engine. CPACKs follow the CPACK-MACRO/1.0
format and are organized into layers with priority-based resolution.

## Format

Every CPACK file MUST begin with the magic string:

```
CPACK-MACRO/1.0
```

Followed by YAML content containing:

### Required Fields

- `meta.id` - Unique identifier for the CPACK
- `meta.layer` - One of: `general`, `style`, `project`, `task`
- `meta.priority` - Numeric priority (higher wins in merge)
- `meta.audience` - Target audience (e.g., "public")

### Optional Fields

- `core.scope.includes` - What this CPACK covers
- `core.scope.excludes` - What this CPACK does not cover
- `core.lexicon_top` - Term definitions
- `core.pointers` - References to chunk indices
- `core.routing` - Conditional routing rules
- `rules.do` - Imperative rules
- `rules.grounding` - Grounding requirements
- `rules.hard_constraints` - Inviolable constraints
- `integrity.expiry` - When this CPACK expires
- `procedure` - Ordered steps for task CPACKs

## Layers

Layers determine merge priority. Higher priority layers override lower ones.

| Layer | Default Priority | Purpose |
|-------|-----------------|---------|
| `general` | 10 | Base rules and lexicon |
| `style` | 30 | Formatting and presentation rules |
| `project` | 50 | Project-specific configuration |
| `task` | 90 | Task-specific overrides |

## Validation Rules

1. Missing magic string: **fail closed**
2. Invalid layer value: **fail closed**
3. Missing `meta.id`: **fail closed**
4. Missing `meta.layer`: **fail closed**
5. Malformed YAML: **fail closed**

## Example

```yaml
CPACK-MACRO/1.0
meta:
  id: CPACK_EXAMPLE_01
  layer: general
  priority: 10
  audience: public
core:
  scope:
    includes:
      - "Example scope"
rules:
  do:
    - "Example rule"
integrity:
  expiry: "none"
```

## Corpus References

- Embedded CPACK specs defined in AD task specification
- Origin: knowledge pack format (commit 1b4e5cf)
