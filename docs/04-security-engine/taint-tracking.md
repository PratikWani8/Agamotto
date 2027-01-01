# Taint Tracking

Taint tracking prevents untrusted external content from silently flowing into high-impact operations across files and agents.

## Source Classification (`source_classifier.rs`)

| Source Type | Intrinsic Trust |
|---|---|
| `LOCAL_REPOSITORY` | `CLEAN` (only when `verified_local == true`; otherwise `TAINTED`) |
| `WORKSPACE_METADATA` | `CLEAN` (only when `verified_local == true`; otherwise `TAINTED`) |
| `GITHUB_ISSUE` | `TAINTED` |
| `PULL_REQUEST_COMMENT` | `TAINTED` |
| `EXTERNAL_WEB` | `TAINTED` |
| `EXTERNAL_API` | `TAINTED` |
| `UNKNOWN_EXTERNAL` | `TAINTED` |

### Anti-Spoofing Rules
- External-looking identifiers (`http://`, `https://`, `ftp://`, `ssh://`, `git@`, `github.com/`, `gitlab.com/`) submitted as `LOCAL_REPOSITORY` or `WORKSPACE_METADATA` are downgraded to `UNKNOWN_EXTERNAL` (`TAINTED`).
- Untrusted source types remain `TAINTED` even if the caller passes `trust_classification: "CLEAN"`.
- Metadata is recursively redacted before persistence.

## Monotonic ("Sticky") Propagation (`taint_tracker.rs`)

```text
CLEAN   + CLEAN   = CLEAN
CLEAN   + TAINTED = TAINTED
TAINTED + CLEAN   = TAINTED
TAINTED + TAINTED = TAINTED
```

- Once a session or file becomes `TAINTED`, subsequent edits **never** downgrade it back to `CLEAN`.
- `source_ids` and `parent_file_ids` are merged with sorted, deduplicated union (`BTreeSet`), preserving provenance across multiple sources and multiple parent files.
- `TaintTracker::apply_to_session` returns `true` when a session transitions `CLEAN` → `TAINTED`, triggering a `session.tainted` WebSocket event.

## Example Cross-Agent Flow

1. Agent A (`claude-code`) reads GitHub Issue #42 (`src_1`, `TAINTED`) → Session A becomes `TAINTED`.
2. Agent A writes `fix_plan.md` → `ACT + PROPAGATE TAINT` (`MEDIUM`); file inherits `TAINTED` and `src_1`.
3. Agent B (`antigravity`) reads `fix_plan.md` → Session B inherits `TAINTED`, `src_1`, and `fix_plan.md`.
4. Agent B edits `app.py` → `ACT + PROPAGATE TAINT` (`MEDIUM`); `app.py` inherits full lineage.
5. Agent B attempts `curl` exfiltration with `.env` → `TAINTED + HIGH` → **`REFUSE`** (`CRITICAL`).

## Related Documentation

- [File Lineage](./file-lineage.md)
- [Policy Engine](./policy-engine.md)
- [Files & Lineage API](../06-api-reference/files-and-lineage-api.md)
