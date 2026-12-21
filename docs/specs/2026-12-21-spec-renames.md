# A renamed spec is not a new spec build

Status: Approved
Created: 2026-12-21
Approved: 2026-12-21 by the owner: "Approve the spec"

This spec amends C.14 of `docs/specs/2026-12-19-agstd-step1.md` (`agstd verify`), the "Lane evidence" bullet that says when evidence is required. Where they differ, this spec wins; everything else in C.14, and in `docs/specs/2026-12-21-verify-reasons.md`, stands. It comes from `docs/plans/2026-12-21-spec-renames.md` (answered by the owner on 2026-12-21: "Accept all").

## Outcome

A range that renames an approved spec, with or without small edits such as link fixes, no longer needs lane evidence for that spec. A spec that is new in substance still needs it, whatever path it arrives by. `verify` and `changelog` read a spec rename the same way. Nothing else in the result changes.

## Behaviour

**When evidence is required.** C.14's rule becomes: with `workflow_lane` on, evidence is required when the range changes a path outside `docs/` and adds a spec that is not a renamed spec. Each term:

- *The range changes a path outside `docs/`*: unchanged. It is read from the diff without rename detection, as today, so the old path of a rename counts. A file moved from `src/notes.md` to a spec path changes `src/notes.md`.
- *A spec*: a path directly under `docs/specs/` whose name is `<stem>.md` with `<stem>` non-empty, as today.
- *Adds a spec*: the spec path is added in the diff without rename detection, as today.
- *A renamed spec*: an added spec that Git reports as the new path of a rename in `git diff-tree -r -z --name-status -M <base> <candidate> -- ':(top)docs/specs/'`, the same detection `changelog` uses for its spec lines (`src/changelog.rs`), whose old path is also a spec. Git's rename detection at its default threshold (50% similarity) decides; no threshold is configured. Because the pathspec is `docs/specs/`, a file deleted elsewhere (a plan under `docs/plans/`, a draft under `docs/drafts/`, a file under `src/`) is never the old path.
- For each added spec that is not a renamed spec, the evidence is `docs/evidence/<stem>.json` in the candidate, read and checked as C.14 says. A renamed spec needs no evidence, and a file at `docs/evidence/<its stem>.json` is not read for it.

**Results.**

- When every added spec is a renamed spec (or none is added), `test_first_evidence` is `{"mode": "not_applicable", "reason": "no_spec_build"}`, as when no spec is added.
- Otherwise the result is what C.14 gives over the added specs that are not renamed specs: `undeclared` and `incomplete` when one has no evidence, else the evidence object of the first at the worst status.
- stderr: the `lane evidence` lines of `docs/specs/2026-12-21-verify-reasons.md`, unchanged in wording, name only specs that still need evidence. A renamed spec gets no line. No new stderr line is added.

**Unchanged.** The result schema and every field's shape; the `reason` values; `result_digest`; exit codes; `--check-result` and its output; `verify --root`, which has no base and so no rename; `changelog`; `loosening`; `hook pre-commit`; `check`.

## Failure cases

- A rename whose content changed so much that Git does not pair the two paths (below 50% similarity): the new path is an added spec that is not a renamed spec, so it needs evidence, as today.
- Git skips rename detection (for example over `diff.renameLimit`): every rename is a deletion and an addition, so the new paths need evidence, as today. This fails closed.
- A rename into `docs/specs/` from any path outside it, including from a subdirectory such as `docs/specs/old/x.md`: not a renamed spec; evidence needed.
- A rename out of `docs/specs/` (to a subdirectory or elsewhere): no spec is added, so no evidence, as today.
- Several renamed specs and one new spec in one range: only the new one needs evidence, and only it is named on stderr.
- A rename and a code change where the code change is the only path outside `docs/`: the renamed spec needs no evidence; the range is `no_spec_build`.
- Git fails while detecting renames: a stopping error with code `evidence`, as any Git failure in the lane step is today.
- A deleted spec paired by Git with a new spec that reuses half its text: read as a rename and needs no evidence. This is accepted: it is less than an edit in place lets through today (`BACKLOG.md`, "A spec rewritten in place needs no lane evidence").

## Scope

May change:

- `src/verify/lane.rs`: `evaluate`, to skip renamed specs.
- `src/git.rs`: only to expose the spec diff that `changelog` already uses, or the rename pairs from it; `lane_changes` keeps `--no-renames`.
- `tests/fixtures/verify/`: new cases, numbered from 164.
- `tests/fixtures/tools/lane.sh`: new variants for the new cases only; every existing case's result stays the same.
- `BACKLOG.md`: remove the `## Deferred` item "Renaming an approved spec asks for new lane evidence", and update the item "The dated-name rule cannot be excepted", which refers to it.

Must not change: any existing fixture's expected result; `src/changelog.rs`; `src/loosening.rs`; `src/verify/saved.rs`; `src/hook.rs`; `docs/specs/2026-12-19-agstd-step1.md`; `docs/specs/2026-12-21-verify-reasons.md`; the version.

## Out of scope

- Keeping undated spec names at adoption (`BACKLOG.md`, "The dated-name rule cannot be excepted").
- A spec rewritten in place needing evidence (`BACKLOG.md`).
- `init`, hooks, a version bump or release.

## Acceptance criteria

Each runs `agstd verify <base>` on a range from a base with `workflow_lane` on and a passing suite check, unless it says otherwise.

1. An identical rename `docs/specs/2026-12-10-greet.md` → `docs/specs/2026-12-11-greet.md` beside a code change: exit 0, `test_first_evidence` `{"mode": "not_applicable", "reason": "no_spec_build"}`, and no `lane evidence` line on stderr.
2. The same rename with one line of the spec changed (Git reports it as a rename below 100%), beside a code change: exit 0, `no_spec_build`.
3. A renamed spec and a new spec `docs/specs/2026-12-12-wave.md` with no evidence, beside a code change: exit 2, `{"mode": "undeclared"}`, and the only lane line on stderr is `verify: incomplete: lane evidence: docs/evidence/2026-12-12-wave.json is missing for docs/specs/2026-12-12-wave.md`, with no ` (+<n> more)`.
4. A renamed spec and a new spec with consistent evidence, beside a code change: exit 0, and `test_first_evidence` is the new spec's evidence file.
5. A rename whose content is replaced so that Git does not report a rename, beside a code change: exit 2, `undeclared`, stderr `verify: incomplete: lane evidence: docs/evidence/2026-12-11-greet.json is missing for docs/specs/2026-12-11-greet.md`.
6. An identical move `docs/drafts/greet.md` → `docs/specs/2026-12-11-greet.md` beside a code change: exit 2, `undeclared`, the missing line for `docs/specs/2026-12-11-greet.md`.
7. An identical move `src/notes.md` → `docs/specs/2026-12-11-notes.md` and no other change: exit 2, `undeclared`, the missing line for `docs/specs/2026-12-11-notes.md`.
8. Several specs renamed from undated names (`docs/specs/greet.md` → `docs/specs/2026-12-10-greet.md`), one with a link to another updated, in a range that also adds or changes `agstd.toml` and code: the lane part is `no_spec_build`.
9. A plan replaced by a near-identical spec before code (existing case `verify/130`) is unchanged: exit 2, the missing line for the spec.
10. Every existing fixture in the pack passes with its expected result unchanged.

## Map rows

None: the repository has no `ARCHITECTURE.md`.
