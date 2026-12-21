# Plan: verify says why a run did not pass

Created: 2026-12-21

## Source

Not a `ROADMAP.md` item. The owner chose friction item F15 from the first adopter (`~/Developer/agent-ui-native-evidence/agstd-adopt/friction.md`), quoted:

> With every check `pass`, `verify` exits 2 and prints nothing on stderr saying why; the result's `error` is `null` (by spec C.14: "missing lane evidence (`undeclared`) … leave `error` null and print no `agstd: error:` line"). I found the cause only by reading `test_first_evidence` in the JSON and then the spec and `src/verify/lane.rs`. A one-line stderr summary (`verify: incomplete: lane evidence undeclared for docs/specs/<first>.md (+14 more)`) would do.

It also closes the `BACKLOG.md` item "A `--prompt-rev` version that differs from the pin does not name itself".

## Outcome

1. When `verify` ends `fail`, `pending` or `incomplete` and top-level `error` is null, stderr names every part that did not pass, one line each, so the cause is readable without opening the JSON or the source.
2. A run that passes, and a run stopped by an error (`agstd: error: …`), print exactly what they print today.
3. The result JSON, its schema and `result_digest`, and `--check-result` are unchanged (recommended option A below).

## Today: every way a run ends `fail`, `pending` or `incomplete` with `error` null

Read from `src/verify.rs` (`inspect`, `worst`) and `src/verify/{checks,lane}.rs` at `bf3a550`. The run's status is the worst of these parts. Today stderr carries only the checks' own output and, with `--out`, the closing `verify: <status>`; without `--out` stderr has nothing from `verify` itself.

| # | Part | Status | Where the result shows it today | Gap |
|---|---|---|---|---|
| 1 | Base is not an ancestor of the candidate | fail | `candidate.base_is_ancestor: false`, `checks: []` | readable in JSON only |
| 2 | `core` (the `check` rules on the candidate's tree) | fail | `checks[0].error`: every rule failure, joined by line feeds | JSON only |
| 3 | A configured check exits non-zero | fail | `checks[i].exit_code`; `error` is null | JSON only |
| 4 | A configured check times out | fail | `checks[i].error`: `timed out after <s> s` | JSON only |
| 5 | A suite's report shows a failure, or a non-zero exit with no or a bad report | fail | `checks[i].error` (wording free, C.14) | JSON only |
| 6 | A check cannot run (not found, slot or setup failure, tracked cache dir) | incomplete | `checks[i].error` | JSON only |
| 7 | A suite exits 0 with no report, or an invalid one | incomplete | `checks[i].error` (wording free) | JSON only |
| 8 | A check needs another host | pending | `checks[i].error`: `needs host <h>, this is <h>` | JSON only |
| 9 | No suite and no `tests_policy.no_tests_reason`; the same for acceptance | incomplete | `suite_presence` / `acceptance_presence` `error` | JSON only |
| 10 | A commit header in the range is invalid | fail | `commit_headers.commits[i].valid: false` | JSON only |
| 11 | `--pr-title` is not a valid header | fail | `commit_headers.pr_title_valid: false` | JSON only |
| 12 | `--pr-title` drops the range's breaking mark | fail | `commit_headers.breaking_preserved: false` | JSON only |
| 13 | A `--prompt-rev` version differs from the pin | fail | nothing: only `prompts_used` lists the value (fixture `verify/132`) | **not shown** |
| 14 | Lane evidence required and missing | incomplete | `test_first_evidence: {"mode": "undeclared"}` | **which spec is not shown**; with several specs, nor how many |
| 15 | Lane evidence present but inconsistent (one of C.14's 16 rules) | fail | `test_first_evidence` is the file's content | **which rule failed is not shown** (fixtures 87–102) |

A run with several specs carries one evidence object (C.14), so the JSON cannot show more than one of 14 and 15 at a time.

## Constraints

- C.14 (`docs/specs/2026-12-19-agstd-step1.md`): top-level `error` and C.1's `agstd: error:` line are only for an error that stops the run. Kept: none of the parts above stops the run, and every part still runs (settled item 4, "one attempt shows every failure"). The new lines start `verify: `, never `agstd: error: `.
- C.14: `--out` prints `verify: <status>` on stderr as its last line. Kept, after the new lines.
- C.14 leaves the wording of suite and presence `error` text free; fixtures ignore `/checks/*/error` there.
- `agstd-verify-result/v1` and `result_digest` (RFC 8785 over the whole result): any new field changes every result's bytes.
- Lane procedure (`agstd docs lane`), plan-to-spec, and the merge gate in `agstd docs rules`.
- F14 will rename things in the Step 1 spec in a separate change; this change should not edit that file if it can avoid it (see question 4).

## Options

**A. stderr only (recommended).** After every part has run and the status is known, and before the result is written, `verify` prints one line per part that did not pass, in this order: base; `checks[]` in result order; commit headers; PR title; prompt revisions; lane evidence. The JSON does not change. Each line is `verify: <part status>: <subject>: <reason>`, one line, control characters replaced by spaces, and a part with many items shows the first and `(+<n> more)`.

| # | Line |
|---|---|
| 1 | `verify: fail: base <base as given> is not an ancestor of HEAD` |
| 2 | `verify: fail: check core: <first rule failure> (+<n> more)` |
| 3 | `verify: fail: check <name>: exit <n>` |
| 4–8 | `verify: <status>: check <name>: <the check's error>` (first line only) |
| 9 | `verify: incomplete: check suite_presence: <error>` (and `acceptance_presence`) |
| 10 | `verify: fail: commit <sha:7>: not a valid header: <stored header line> (+<n> more)` |
| 11 | `verify: fail: pr title: not a valid header` |
| 12 | `verify: fail: pr title: the range has a breaking change and the title has no breaking mark` |
| 13 | `verify: fail: prompt revision <rev>: <version> differs from the pin <pin> (+<n> more)` |
| 14 | `verify: incomplete: lane evidence: docs/evidence/<stem>.json is missing for docs/specs/<stem>.md (+<n> more)` |
| 15 | `verify: fail: lane evidence: docs/evidence/<stem>.json: <rule>`, one line per inconsistent file |

For 15, `<rule>` is the first rule that fails, in the order C.14 lists them, from this fixed list: `spec_path is not <spec>`, `spec_sha is not the candidate's blob at <spec>`, `current_base_sha is not the base`, `original_base_sha is not an ancestor of the base`, `no attempts`, `attempts are not numbered 1 to n`, `attempt 1 has a correction_reason`, `attempt <n> has no correction_reason`, `attempt <n>: test_patch does not match test_patch_sha256`, `the last attempt is not assertion_failure`, `the last attempt exited 0`, `the last attempt has no failing_ids`, `the last attempt has failing_ids outside selected_ids`, `baseline_run exited <n>`, `final_patch_sha256 does not match the candidate's tests`, `matches_last_attempt is wrong`, `post_failure_test_changes does not list the changed test paths`, `prompt revision <rev> differs from the pin <pin>`. This needs `lane.rs`'s `consistent` and `agrees_with_git` to return the failing rule instead of `false`; the status they give does not change.

Line 14 departs from F15's suggested wording to name the file to create; F15's form (`lane evidence undeclared for docs/specs/<first>.md (+14 more)`) is the alternative.

Why A: the JSON already holds 12 of the 15 causes; stderr is what a person or agent sees when the JSON is redirected to a file or written with `--out`, which is the adopter's case. A changes no saved result.

**B. stderr as in A, plus a result field** such as `"reasons": [{"part", "status", "message"}]`, present on every run (`[]` on a pass). Effects:

- Every result's bytes and `result_digest` change. Every `stdout_json` and `result_json` fixture in `verify/` (about 140) gains the field, and `tools/mkresult.py` must emit it.
- `--check-result` (`src/verify/saved.rs`, `valid`) does not reject unknown keys today, so a v0.1.0 binary would accept a new result. A new binary must either require the field, so a result saved by v0.1.0 fails with exit 2 `malformed or contradictory verification result` even offline, or treat it as optional, which lets a hand-made result omit it. Online checks of an old result already fail (exit 1) once `agstd_version` differs.
- Honest versioning would rename the schema to `agstd-verify-result/v2`, which is a breaking change for anything that reads results.

Not recommended now: the gain over A is three facts (13–15) in machine-readable form, and the cost is a schema change. Proposed instead as a `BACKLOG.md` item.

**C. Put the reason in top-level `error`.** Rejected: it breaks C.14's rule and the `--check-result` invariant that a result with `error` has empty `checks`, and it would mark a run as stopped when every check ran.

## `hook pre-commit`

Not silent, and no change proposed. Read from `src/hook.rs`: every non-pass outcome already prints its own stdout line (C.13 H1): the `check --staged` `fail:` lines, `run <name>: fail, exit <n>`, `run <name>: fail, timed out after <s> s`, `run <name>: incomplete: <reason>` and `run <name>: skipped: …`, then `hook: <n> failed`. Exit 2 happens only when a `run … incomplete: <reason>` line was printed. The hook has no lane, header or prompt parts.

## Dependencies

None outside this repo. The F14 change edits the same spec file; see question 4.

## Out of scope

- F14 (spec renames) and `init` behaviour.
- A result field (option B); `--check-result` output, which still prints `check-result: not a full pass` with no reason.
- Any change to exit codes, statuses, `error`, the JSON, or the `agstd: error:` and `agstd: interrupted` lines.
- A version bump or release (question 5).

## Acceptance examples

1. Outcome 1, lane missing for 15 specs, every check passing (the adopter's case): exit 2, JSON unchanged, stderr ends `verify: incomplete: lane evidence: docs/evidence/<first stem>.json is missing for docs/specs/<first stem>.md (+14 more)`.
2. Outcome 1, a check `build` exits 1 and `far` needs another host (fixture `verify/04`): exit 1, stderr is `verify: fail: check build: exit 1` then `verify: pending: check far: needs host <h>, this is <h>`; the order follows `checks[]`.
3. Outcome 1, `--prompt-rev lane@v0.2.0…` (fixture `verify/132`): exit 1, stderr `verify: fail: prompt revision lane@v0.2.0+skill:local@v0.1.0: v0.2.0 differs from the pin v0.1.0`.
4. Outcome 1, evidence whose `current_base_sha` is wrong (fixture `verify/88`): exit 1, stderr `executed 2 passed 2 failed 0` (the toy suite's own line) then `verify: fail: lane evidence: docs/evidence/2026-12-10-greet.json: current_base_sha is not the base`.
5. Outcome 1 with `--out` (fixture `verify/54`): stderr `verify: fail: check build: exit 1` then `verify: fail`.
6. Outcome 2, a pass: stderr unchanged (fixtures `verify/01`, `53`).
7. Outcome 2, a stopping error (fixture `verify/41`, pin mismatch): stderr is still only `agstd: error: .agstd-version pins v0.2.0 but this is agstd v0.1.0`.
8. Failure example: a core failure with three rule failures prints one line with `(+2 more)`, never three lines and never a line feed inside a line.

## Fixtures that would change (option A)

Every non-passing `verify/` case whose `error` is null gains lines on stderr; no `stdout_json` or `result_json` changes. 59 cases:

- stderr today empty, gains reason lines (40): 02, 03, 04, 05, 06, 07, 09, 12, 13, 14, 16, 17, 20–32, 35, 36, 37, 49, 59, 60, 62, 63, 64, 65, 67, 68, 70, 132, 153.
- stderr today `executed 2 passed 2 failed 0\n`, gains a lane line after it (18): 87–102, 110, 130.
- stderr today `verify: fail\n` (`--out`): 54 gains its line before that.
- Suite cases whose error wording C.14 leaves free (20–32, 35–37) and core cases 12, 13, 153 would assert the stable prefix (`verify: fail: check tests: `) through `stderr_prefix`, not the free text, unless the owner wants that wording fixed.

New cases: several missing evidence files (`+<n> more`), core with several failures, several invalid headers, a run mixing a missing and an inconsistent evidence file, and `pr title` lines 11 and 12 together with an invalid header.

## Open questions

1. **Option A (stderr only), B (stderr and a result field) or C?** Recommended: A, with B as a `BACKLOG.md` item. Blocking.
2. **Line format and wording** as in the table under A, including line 14's wording rather than F15's. Recommended: as written. Blocking.
3. **Name the failing lane rule (line 15)?** It is the only part of A that changes `lane.rs` logic beyond printing. Recommended: yes; without it fixtures 87–102 still say only "inconsistent". Blocking.
4. **Where the spec change goes.** plan-to-spec writes a new spec. Recommended: a new `docs/specs/2026-12-21-verify-reasons.md` that amends C.14 by reference and leaves the Step 1 spec untouched, so the F14 change does not conflict; its code commits then need lane evidence `docs/evidence/2026-12-21-verify-reasons.json`, which the lane produces anyway. The alternative is editing C.14 in place. Blocking.
5. **Version.** Recommended: no version bump in this change; `agstd_version` stays `v0.1.0`, so no fixture's JSON moves and adopters' pins keep working; the release is a separate decision. Blocking only if you want a bump.
6. **Where this plan is committed.** The planning procedure commits a plan on the trunk; the session brief says to work on a branch and push nothing. Recommended: commit this plan, with your answers, on local `main` as `docs: plan verify-reasons` (nothing pushed), then branch `verify-reasons` from it for the spec. Not blocking for behaviour.

## Answers

2026-12-21, the owner, to all six questions with the recommended answers: "Accept all". So: option A (stderr only; the result field goes to `BACKLOG.md`); the line wording as in the table under A; line 15 names the failing lane rule; a new spec `docs/specs/2026-12-21-verify-reasons.md` amends C.14 by reference; no version bump; this plan is committed on local `main`.
