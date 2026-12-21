# verify says why a run did not pass

Status: Approved
Created: 2026-12-21
Approved: 2026-12-21 by the owner: "Approve the spec"

This spec amends C.14 of `docs/specs/2026-12-19-agstd-step1.md` (`agstd verify`). Where they differ on stderr, this spec wins; everything else in C.14 stands. It comes from `docs/plans/2026-12-21-verify-reasons.md` (answered by the owner on 2026-12-21: "Accept all").

## Outcome

When `verify` ends `fail`, `pending` or `incomplete` and top-level `error` is null, stderr names every part that did not pass, one line each, so the cause is readable without the JSON or the source. A passing run, a run stopped by an error, and an interrupted run print what they print today. The result JSON, its schema, `result_digest`, the exit code and `--check-result` do not change.

## Behaviour

**When.** A run that reaches its status (no stopping error, no interrupt) and whose status is not `pass` writes reason lines to stderr. They come after every check has finished, so after any output the checks wrote to stderr, and before the result is written. With `--out`, the closing `verify: <status>` line follows them. A `pass` writes none. A stopping error (C.14's eight codes) writes only C.1's `agstd: error:` line, as today. An interrupt writes only `agstd: interrupted`, as today, unless it arrives after the reason lines were written.

**One line per part.** Each line is `verify: <part status>: <subject>: <reason>` and a line feed. Text taken from the run (an error, a header, a revision) is its first line only, with every control character replaced by a space. When a part has several items, the line names the first and ends ` (+<n> more)`, where `<n>` counts the rest. Lines appear in this order, each only when its part did not pass:

1. Base. When the base is not an ancestor of the candidate: `verify: fail: base <base> is not an ancestor of HEAD`, where `<base>` is the argument as given. Such a run has no checks, header lines follow as below, and no lane or prompt line is written.
2. Checks, in `checks[]` order (`core`, the configured checks, `suite_presence`, `acceptance_presence`), one line for each entry whose status is not `pass`:
   - with a non-null `error`: `verify: <status>: check <name>: <first line of error>`, plus ` (+<n> more)` when `error` has `<n>` further non-empty lines (the `core` entry joins its rule failures with line feeds);
   - with a null `error` (a check that exited non-zero): `verify: fail: check <name>: exit <exit_code>`.
3. Commit headers. When any commit in the range has `valid: false`: `verify: fail: commit <sha:7>: not a valid header: <header>`, for the first such commit in range order (oldest first), plus ` (+<n> more)` for the others. `<header>` is the result's `header` field and may be empty.
4. PR title. When `pr_title_valid` is false: `verify: fail: pr title: not a valid header`. When the title is valid and `breaking_preserved` is false: `verify: fail: pr title: the range has a breaking change and the title has no breaking mark`.
5. Prompt revisions. When a `--prompt-rev` value's version differs from the pin: `verify: fail: prompt revision <rev>: <version> differs from the pin <pin>`, for the first such value in argument order, plus ` (+<n> more)`. `<version>` is the part before any `+skill:`.
6. Lane evidence, over every spec that requires evidence (C.14), in path byte order:
   - when one or more evidence files are missing: `verify: incomplete: lane evidence: docs/evidence/<stem>.json is missing for docs/specs/<stem>.md` for the first, plus ` (+<n> more)`;
   - then, for each evidence file that is present and inconsistent: `verify: fail: lane evidence: docs/evidence/<stem>.json: <rule>`.

**The lane rule.** `<rule>` is the first of these that the file breaks, in the order C.14 lists the inconsistencies (1 and 5 added). A rule that applies to attempts is checked across every attempt, in order, before the next rule:

1. `spec_path is not docs/specs/<stem>.md`
2. `spec_sha is not the candidate's blob at docs/specs/<stem>.md`
3. `current_base_sha is not the base`
4. `original_base_sha is not an ancestor of the base`
5. `no attempts`
6. `attempt <i> is numbered <n>` (the `<i>`-th attempt, counted from 1, carries `attempt` `<n>`)
7. `attempt 1 has a correction_reason`
8. `attempt <n> has no correction_reason`
9. `attempt <n>: test_patch does not match test_patch_sha256`
10. `the last attempt is not assertion_failure`
11. `the last attempt exited 0`
12. `the last attempt has no failing_ids`
13. `the last attempt has failing_ids outside selected_ids`
14. `baseline_run exited <n>`
15. `final_patch_sha256 does not match the candidate's tests`
16. `matches_last_attempt is wrong`
17. `post_failure_test_changes does not list the changed test paths`
18. `prompt revision <rev> differs from the pin <pin>` (the first such entry of `prompts_used`)

Which files are consistent, and the status and JSON they give, do not change; only the line names the rule. With `--root` the base in rules 3 and 4 is the empty tree, as today.

**Unchanged.** stdout; the `--out` file; every JSON field; `result_digest`; exit codes; the `agstd: error:` and `agstd: interrupted` lines; `--check-result` and its output; `agstd hook pre-commit`, which already prints a line for every part that did not pass (C.13 H1).

## Failure cases

- A part with no item to name cannot occur: a non-pass check always has an `error` or an integer `exit_code`, and every other part is written only when it has at least one item.
- An `error` or header holding line feeds or other control characters: only its first line is used, and control characters become spaces, so every reason is exactly one line.
- An empty header (a merge commit with no header line): the line ends `not a valid header: ` with nothing after the colon and space.
- Malformed evidence (not JSON, wrong schema, missing field): still a stopping error with code `evidence` and C.1's line, never a reason line.
- Several specs where some evidence is missing and some inconsistent: the missing line first, then one line per inconsistent file.
- A pending check on a run that also fails: both lines are written; reasons are not limited to the parts at the run's status.
- An interrupt after the reason lines are written: those lines stay on stderr, then `agstd: interrupted`, exit 130, no result.

## Scope

May change:

- `src/verify.rs`: build and print the lines.
- `src/verify/lane.rs`: return the failing rule from the consistency checks while keeping their outcome; `src/verify/saved.rs` only as far as it calls them.
- `tests/fixtures/verify/`: the expected stderr of the 59 cases listed below, and new cases.
- `src/docs/rules.md` or `src/docs/lane.md` only if a procedure quotes verify's stderr (none found on reading).

Must not change: any `stdout_json` or `result_json`; `src/hook.rs`; `docs/specs/2026-12-19-agstd-step1.md`; the version.

Expected stderr that changes, by case number in `tests/fixtures/verify/` (59):

- stderr empty today, gains reason lines (40): 02, 03, 04, 05, 06, 07, 09, 12, 13, 14, 16, 17, 20, 21, 22, 23, 24, 25, 26, 27, 28, 29, 30, 31, 32, 35, 36, 37, 49, 59, 60, 62, 63, 64, 65, 67, 68, 70, 132, 153.
- stderr `executed 2 passed 2 failed 0` today, gains a lane line after it (18): 87–102, 110, 130.
- `--out`, stderr `verify: fail` today (1): 54 gains its line before that.

Cases whose `error` wording C.14 leaves free or a fixture ignores (the suite cases 20–32, 35–37 and the `core` case 13) assert the stable start of their line through `stderr_prefix`, for example `verify: incomplete: check tests: `; the rest assert stderr exactly.

## Out of scope

- A result field carrying the reasons (in `BACKLOG.md`).
- A reason on `--check-result`'s `check-result: not a full pass`.
- F14 (spec renames), `init`, any version bump or release.

## Acceptance criteria

1. A run whose only non-pass part is missing lane evidence for several specs exits 2, its JSON is unchanged, and stderr ends with the one line `verify: incomplete: lane evidence: docs/evidence/<first stem>.json is missing for docs/specs/<first stem>.md (+<n> more)`.
2. A configured check that exits non-zero gives `verify: fail: check <name>: exit <n>`.
3. A check with an `error` gives `verify: <status>: check <name>: <error>`, for `fail` (timeout), `incomplete` (not found) and `pending` (another host).
4. Reason lines for checks follow `checks[]` order and come after the checks' own stderr (fixture 04: its two lines in the order of its `checks[]` entries).
5. `core` with several rule failures gives one line ending ` (+<n> more)`.
6. A missing suite or acceptance reason gives `verify: incomplete: check suite_presence: …` and `… acceptance_presence: …`.
7. The base-not-ancestor case gives `verify: fail: base <base> is not an ancestor of HEAD` and no other line except header lines.
8. An invalid stored header gives the `commit <sha:7>` line; several give ` (+<n> more)`.
9. An invalid PR title gives `verify: fail: pr title: not a valid header` alone; a valid title that drops a breaking mark gives the breaking-mark line.
10. A `--prompt-rev` whose version differs gives the prompt revision line naming that value and its version.
11. Each of the 16 lane inconsistency cases (87–102) gives `verify: fail: lane evidence: docs/evidence/2026-12-10-greet.json: <rule>` with the rule that case breaks, after `executed 2 passed 2 failed 0`.
12. A run with one missing and one inconsistent evidence file gives the missing line, then the inconsistent line.
13. With `--out`, the reason lines come before `verify: <status>`.
14. A passing run, a stopping error and an interrupt print exactly what they print at the base; no `stdout_json` or `result_json` in the pack changes.
15. Every reason is one line: an `error` with several lines contributes its first line and a count.

## Map rows

None: the repository has no `ARCHITECTURE.md`.
