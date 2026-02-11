# Corpus Secret Scan ... Quarantine Report

**Date of scan:** 2026-02-11
**Scanned directory:** `/home/user/Convergence-Engine/corpus/_extracted/`
**Quarantine directory:** `/home/user/Convergence-Engine/corpus/_quarantine/`

---

## Summary

A recursive, case-insensitive grep scan was performed across all extracted corpus files for 9 secret patterns. A total of **48 pattern hits** were found across **14 unique files**. Every hit was analyzed for whether it contains a real secret value or is merely a documentation reference, config template, placeholder, or code example.

**Result: Zero real secrets found. Zero files quarantined.**

All 48 hits are false positives ... documentation references, placeholder values (e.g., `sk-...`, `ghp_your_token_here`, `<password>`, `****`), env var name mentions in code/specs, or test-suite examples that intentionally use dummy values.

A secondary scan for actual key material patterns (`sk-` followed by 20+ alphanumeric characters, `ghp_` followed by 20+ characters, and `AKIA` AWS key prefixes) returned zero matches, confirming no real credentials are present.

---

## Pattern Hits Detail

### Pattern: `BEGIN PRIVATE KEY`

| # | File | Line | Match Context | Verdict |
|---|------|------|---------------|---------|
| 1 | `.../Mathison/version-one/version-one-legacy/docs/31-governance/cif-spec.md` | 219 | `- Private keys (BEGIN PRIVATE KEY)` | **False positive ... reference only.** Documentation listing blocked patterns. |

### Pattern: `AWS_SECRET_ACCESS_KEY`

No matches found.

### Pattern: `OPENAI_API_KEY`

| # | File | Line | Match Context | Verdict |
|---|------|------|---------------|---------|
| 1 | `.../Mathison/README.md` | 135 | `OPENAI_API_KEY=sk-...` | **False positive ... reference only.** Placeholder in setup instructions. |
| 2 | `.../Mathison/docs/specs/v2.2-model-bus.md` | 70 | `openai: { api_key: process.env.OPENAI_API_KEY }` | **False positive ... reference only.** Code example reading from env. |
| 3 | `.../Mathison/docs/specs/v2.2-model-bus.md` | 83 | Table cell listing env var name `OPENAI_API_KEY` | **False positive ... reference only.** Spec table. |
| 4 | `.../Mathison/docs/specs/v2.2-model-bus.md` | 177 | `OPENAI_API_KEY=sk-...` | **False positive ... reference only.** Placeholder in .env example block. |
| 5 | `.../Mathison/docs/specs/v2.2-model-bus.md` | 192 | `api_key: process.env.OPENAI_API_KEY` | **False positive ... reference only.** Code example reading from env. |

### Pattern: `ANTHROPIC_API_KEY`

| # | File | Line | Match Context | Verdict |
|---|------|------|---------------|---------|
| 1 | `.../Mathison/README.md` | 136 | `ANTHROPIC_API_KEY=sk-ant-...` | **False positive ... reference only.** Placeholder in setup instructions. |
| 2 | `.../Mathison/docs/specs/v2.2-model-bus.md` | 71 | `anthropic: { api_key: process.env.ANTHROPIC_API_KEY }` | **False positive ... reference only.** Code example reading from env. |
| 3 | `.../Mathison/docs/specs/v2.2-model-bus.md` | 84 | Table cell listing env var name `ANTHROPIC_API_KEY` | **False positive ... reference only.** Spec table. |
| 4 | `.../Mathison/docs/specs/v2.2-model-bus.md` | 178 | `ANTHROPIC_API_KEY=sk-ant-...` | **False positive ... reference only.** Placeholder in .env example block. |
| 5 | `.../Mathison/docs/specs/v2.2-model-bus.md` | 196 | `api_key: process.env.ANTHROPIC_API_KEY` | **False positive ... reference only.** Code example reading from env. |
| 6 | `.../version-one-legacy/docs/31-governance/governance-claims.md` | 145 | `Requires ANTHROPIC_API_KEY` | **False positive ... reference only.** Feature table. |
| 7 | `.../version-one-legacy/docs/20-architecture/quadratic-bridge.md` | 111 | `ANTHROPIC_API_KEY=sk-...` | **False positive ... reference only.** Placeholder in CLI example. |
| 8 | `.../version-one-legacy/docs/20-architecture/quadratic-bridge.md` | 137 | Describes env var name | **False positive ... reference only.** Documentation. |
| 9 | `.../version-one-legacy/docs/20-architecture/quadratic-bridge.md` | 348 | `export ANTHROPIC_API_KEY=sk-...` | **False positive ... reference only.** Placeholder in example. |
| 10 | `.../version-one-legacy/docs/00-start-here/quickstart.md` | 205 | Table cell listing env var name | **False positive ... reference only.** Config table. |
| 11 | `.../version-one-legacy/docs/61-operations/deployment.md` | 152 | `export ANTHROPIC_API_KEY="sk-ant-your_key_here"` | **False positive ... reference only.** Explicit placeholder text. |
| 12 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 52 | `export ANTHROPIC_API_KEY="sk-ant-..."` | **False positive ... reference only.** Placeholder. |
| 13 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 61 | Provider logic description referencing env var name | **False positive ... reference only.** Documentation. |
| 14 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 120 | Fallback order description | **False positive ... reference only.** Documentation. |
| 15 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 190 | `export ANTHROPIC_API_KEY="sk-ant-..."` | **False positive ... reference only.** Placeholder. |
| 16 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 251 | Troubleshooting text referencing env var name | **False positive ... reference only.** Documentation. |
| 17 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 254 | Troubleshooting text referencing env var name | **False positive ... reference only.** Documentation. |
| 18 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 259 | Best practices referencing env var name | **False positive ... reference only.** Documentation. |
| 19 | `.../version-one-legacy/RELEASE-NOTES-1.0.md` | 247 | `export ANTHROPIC_API_KEY="sk-ant-..."` | **False positive ... reference only.** Placeholder in release notes. |

### Pattern: `GITHUB_TOKEN`

| # | File | Line | Match Context | Verdict |
|---|------|------|---------------|---------|
| 1 | `.../version-one-legacy/.github/PR-v1.0.0-MERGE.md` | 72 | `Add GITHUB_TOKEN for LLM` | **False positive ... reference only.** PR checklist item. |
| 2 | `.../version-one-legacy/docs/00-start-here/quickstart.md` | 176 | `export GITHUB_TOKEN="ghp_your_token_here"` | **False positive ... reference only.** Explicit placeholder text. |
| 3 | `.../version-one-legacy/docs/00-start-here/quickstart.md` | 204 | Table cell listing env var name | **False positive ... reference only.** Config table. |
| 4 | `.../version-one-legacy/docs/61-operations/deployment.md` | 149 | `export GITHUB_TOKEN="ghp_your_token_here"` | **False positive ... reference only.** Explicit placeholder text. |
| 5 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 33 | `export GITHUB_TOKEN="ghp_your_token_here"` | **False positive ... reference only.** Placeholder. |
| 6 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 35 | `-H "Authorization: Bearer $GITHUB_TOKEN"` | **False positive ... reference only.** Curl example using env var. |
| 7 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 51 | `unset GITHUB_TOKEN` | **False positive ... reference only.** Shell command in docs. |
| 8 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 61-62 | Provider logic and token injection description | **False positive ... reference only.** Documentation. |
| 9 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 72 | `export GITHUB_TOKEN="ghp_your_token_here"` | **False positive ... reference only.** Placeholder. |
| 10 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 82 | `export GITHUB_TOKEN="your_token"` | **False positive ... reference only.** Placeholder. |
| 11 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 119 | Fallback order description | **False positive ... reference only.** Documentation. |
| 12 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 134 | `window.__GITHUB_TOKEN__ = 'your_token'` | **False positive ... reference only.** Placeholder in JS example. |
| 13 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 163 | `token = os.environ["GITHUB_TOKEN"]` | **False positive ... reference only.** Python example reading from env. |
| 14 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 187 | `export GITHUB_TOKEN="ghp_..."` | **False positive ... reference only.** Placeholder. |
| 15 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 206 | `export GITHUB_TOKEN="your_token"` | **False positive ... reference only.** Placeholder. |
| 16 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 217 | `'Authorization': 'Bearer ' + process.env.GITHUB_TOKEN` | **False positive ... reference only.** Code example reading from env. |
| 17 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 246 | Troubleshooting text | **False positive ... reference only.** Documentation. |
| 18 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 254 | Troubleshooting text | **False positive ... reference only.** Documentation. |
| 19 | `.../version-one-legacy/docs/45-integrations/github-models-setup.md` | 260 | Best practices text | **False positive ... reference only.** Documentation. |
| 20 | `.../version-one-legacy/RELEASE-NOTES-1.0.md` | 147 | `Just set GITHUB_TOKEN environment variable` | **False positive ... reference only.** Release notes. |
| 21 | `.../version-one-legacy/RELEASE-NOTES-1.0.md` | 214 | `export GITHUB_TOKEN="ghp_your_token_here"` | **False positive ... reference only.** Placeholder. |
| 22 | `.../version-one-legacy/RELEASE-NOTES-1.0.md` | 230 | `export GITHUB_TOKEN="ghp_your_token_here"` | **False positive ... reference only.** Placeholder. |
| 23 | `.../version-one-legacy/RELEASE-NOTES-1.0.md` | 246 | `export GITHUB_TOKEN="ghp_..."` | **False positive ... reference only.** Placeholder. |
| 24 | `.../version-one-legacy/RELEASE-NOTES-1.0.md` | 414 | `Add GITHUB_TOKEN if using LLM` | **False positive ... reference only.** Upgrade instructions. |

### Pattern: `password=`

| # | File | Line | Match Context | Verdict |
|---|------|------|---------------|---------|
| 1 | `.../Mathison/README.md` | 128 | `POSTGRES_PASSWORD=your_password` | **False positive ... reference only.** Placeholder in setup instructions. |
| 2 | `.../version-one-legacy/docs/READY_FOR_HUMAN/MOBILE_SIGNING_SETUP.md` | 47 | `MATHISON_RELEASE_STORE_PASSWORD=<your-keystore-password>` | **False positive ... reference only.** Template with angle-bracket placeholder. |
| 3 | `.../version-one-legacy/docs/READY_FOR_HUMAN/MOBILE_SIGNING_SETUP.md` | 49 | `MATHISON_RELEASE_KEY_PASSWORD=<your-key-password>` | **False positive ... reference only.** Template with angle-bracket placeholder. |
| 4 | `.../version-one-legacy/docs/60-mobile/play_store.md` | 182 | `export MATHISON_KEYSTORE_PASSWORD=<password>` | **False positive ... reference only.** Template with angle-bracket placeholder. |
| 5 | `.../version-one-legacy/docs/60-mobile/play_store.md` | 183 | `export MATHISON_KEY_PASSWORD=<password>` | **False positive ... reference only.** Template with angle-bracket placeholder. |
| 6 | `.../version-one-legacy/docs/60-mobile/react-native-app-guide.md` | 641 | `MATHISON_RELEASE_STORE_PASSWORD=****` | **False positive ... reference only.** Redacted placeholder. |
| 7 | `.../version-one-legacy/docs/60-mobile/react-native-app-guide.md` | 642 | `MATHISON_RELEASE_KEY_PASSWORD=****` | **False positive ... reference only.** Redacted placeholder. |

### Pattern: `passwd=`

No matches found.

### Pattern: `secret=`

| # | File | Line | Match Context | Verdict |
|---|------|------|---------------|---------|
| 1 | `.../Origin/origin/utils/origin_orgasystem_utils/crates/dpack_core/src/pack.rs` | 480 | `std::fs::write(repo_dir.path().join("secret.env"), "SECRET=abc").unwrap();` | **False positive ... reference only.** Unit test using dummy value `abc` to verify secret files are excluded from packing. |
| 2 | `.../Origin/origin/docs/15_roundtree_architecture.md` | 444 | `secret=abc` in a conformance table with `DENY` verdict | **False positive ... reference only.** Test case documentation for input validation. |
| 3 | `.../Origin/origin/docs/18_conformance_suite_guide.md` | 97 | `secret=` in a conformance table with `DENY` verdict | **False positive ... reference only.** Test case documentation for input validation. |

### Pattern: `token=`

All `token=` matches overlap with the `GITHUB_TOKEN` hits already listed above. Values are all placeholders like `"ghp_your_token_here"`, `"your_token"`, or `"ghp_..."`. No additional unique hits.

---

## Quarantined Files

**None.** No files were moved to quarantine.

---

## Secondary Validation

In addition to the 9 primary pattern searches, the following secondary scans were performed to catch real credential material that might not match the primary patterns exactly:

| Secondary Pattern | Description | Matches |
|---|---|---|
| `sk-[a-zA-Z0-9]{20,}` | Real OpenAI/Anthropic API keys | 0 |
| `ghp_[a-zA-Z0-9]{20,}` | Real GitHub personal access tokens | 0 |
| `AKIA[A-Z0-9]{16,}` | Real AWS access key IDs | 0 |

All secondary scans returned zero matches, confirming no real credentials are embedded in the corpus.

---

## Conclusion

The extracted corpus is clean. All 48 pattern hits across 14 files are documentation references, configuration templates with explicit placeholder values, code examples that read from environment variables at runtime, or test cases using intentional dummy data. No real secrets, credentials, or key material were found. No files required quarantine.
