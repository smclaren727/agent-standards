# Plan: a renamed spec is not a new spec build

Created: 2026-12-21

## Source

Not a `ROADMAP.md` item. The owner chose friction item F14 from the first adopter, which is also the `BACKLOG.md` item under `## Deferred`, "Renaming an approved spec asks for new lane evidence". F14 in the adopter's words, shortened:

> The dated-name rule makes an adopting repo rename its specs (`git mv docs/specs/x.md docs/specs/YYYY-MM-DD-x.md`). `verify` finds lane specs with `git diff-tree --no-renames` (`src/git.rs` `lane_changes`), so every rename is an added spec. […] lane evidence is required for 15 spec builds that never happened.

Its result: every check `pass`, `verify` exit 2, `"status": "incomplete"`, `"test_first_evidence": {"mode": "undeclared"}`. Friction item F7 (the `BACKLOG.md` item "The dated-name rule cannot be excepted") is the cause of those renames, and is option f below.

## Outcome

1. A range that renames an approved spec, with or without small edits such as link fixes, and also changes code, no longer needs lane evidence for that spec: `verify` reports `test_first_evidence` as `{"mode": "not_applicable", "reason": "no_spec_build"}` when no other spec is added.
2. A spec that is new in substance still needs evidence, whatever path it arrives by: a new file, a plan replaced by a spec (fixture `verify/130`), a file moved in from outside `docs/specs/`, or a rename whose content changed too much to count as one.
3. `verify`, `changelog` and `loosening` agree on what a rename is.
4. Nothing else in the result changes: no new field, no new `reason` value, no schema change, the same exit codes and `--check-result`.

## Today

Read from `src/git.rs` and `src/verify/lane.rs` at `0fc8319`, and run in a scratch repository with `agstd` v0.1.0.

- `lane::evaluate` takes `git::lane_changes(base, head)`, a `diff-tree --no-renames --name-status` over the range. If every changed path is under `docs/`, the result is `no_spec_build`. Otherwise every `added` path directly under `docs/specs/` named `<stem>.md` needs `docs/evidence/<stem>.json` (C.14, "Lane evidence").
- A rename is one `deleted` and one `added` path, so the new name needs evidence. Scratch run, identical rename plus a one-line code change: `incomplete`, `{"mode": "undeclared"}`, stderr `verify: incomplete: lane evidence: docs/evidence/2026-12-11-greet.json is missing for docs/specs/2026-12-11-greet.md`.
- **A spec rewritten in place needs no evidence.** Scratch run, the same spec's whole text replaced by an unrelated feature plus a code change: `pass`, `{"mode": "not_applicable", "reason": "no_spec_build"}`. Only a new path is caught. So a rename that carries a rewrite is caught today only because it moves the file; keeping the path would have passed it.
- `changelog` (`src/changelog.rs`) and `loosening` (`src/loosening.rs`) call `git::diff`, which is `diff-tree -M`: Git's rename detection at its default 50% similarity. `changelog` already lists such a change as `renamed \`<old>\` -> \`<new>\``. So today `changelog` calls a change a rename that `verify` calls a new spec.

## The real case

The adopter's range `3b1830b..8f36996` (one commit, read only, nothing changed there). `git diff-tree -M --name-status` over `docs/specs/` finds 15 renames, every one `docs/specs/<topic>.md` → `docs/specs/<date>-<topic>.md`:

| Similarity | Count | What changed |
|---|---|---|
| 100% | 7 | nothing |
| 99%, 98%, 97%, 97% | 4 | links to the other renamed specs |
| 95%, 95% | 2 | links |
| 92% | 1 | six links |
| 87% | 1 | one link in a 159-line file whose first paragraph is one long line |

In all, 21 lines changed in 15 files, all link targets. The same range changes 30+ paths outside `docs/` (`agstd.toml`, the hooks, `AGENTS.md`, `Sources/`, `Tests/`) and adds no `docs/evidence/` file. Before this range the adopter's 678 commits contain no spec rename, and this repository's 235 commits contain none. Outside adoption a spec rename is rare: a topic renamed, a date corrected.

This repository's own bootstrap run was `verify --root`, where every spec is added; its accepted `incomplete` (`docs/decisions/2026-12-20-agstd-bootstrap-config.md`) is not a rename case and no option here changes it.

## Constraints

- C.14 of `docs/specs/2026-12-19-agstd-step1.md`, "Lane evidence": evidence is required when the range adds a file directly under `docs/specs/` and changes a path outside `docs/`.
- `docs/specs/2026-12-21-verify-reasons.md`: the wording of the `lane evidence` stderr lines.
- The rule fails closed, and should stay that way: a rename must not become a way to bring in a new spec and skip test-first evidence.
- No change to the result schema, `result_digest` or `--check-result` (a schema change is its own backlog item, "The verify result does not carry its reasons").
- Out of this change: `init`, hooks, the dated-name rule itself.

## Options

For each: what it lets through that it should not, what it still blocks that it should not, and the real case.

**a. Exempt only a byte-identical rename** (same blob id at both paths).
- Lets through: nothing new; the content is the approved spec.
- Still blocks: every rename that fixes its own links, which a rename of linked specs forces. 8 of the adopter's 15.
- Real case: still `incomplete` (8 specs missing evidence). `changelog` calls all 15 renamed; `verify` would call 8 of them new. Inconsistent.

**b. Exempt a rename that Git detects, at a fixed similarity threshold**, with both the old and the new path directly under `docs/specs/` and named `<stem>.md`.
- At **50%** (Git's default, the threshold `changelog` and `loosening` already use):
  - Lets through: a rename whose content changed by up to about half, and the pairing of a deleted spec with a new spec that shares half its text with it (a heavily templated spec). Both are less than an in-place rewrite lets through today, which passes at 0% similarity.
  - Still blocks: a rename with a rewrite below 50%, which fails closed as today.
  - Real case: all 15 exempt; the lane part passes.
  - Consistent with `changelog` and `loosening` by construction, if all three use the same detection.
- At **90%**: lets through less (a tenth of a spec rewritten under a rename) but blocks the adopter's 87% link fix, so the real case stays `incomplete` (1 spec). Similarity falls fast in a short file with long lines, so any fixed high threshold will block some honest link-fix renames. `verify` would also disagree with `changelog` between 50% and 90%.
- Old path required under `docs/specs/`: without it, fixture `verify/130` (a plan deleted and a near-identical spec added before code) would read as a rename from `docs/plans/` and lose its evidence requirement. The same requirement keeps a file moved in from `docs/drafts/` or `src/` a new spec.

**c. Exempt a rename whose new name is `<date>-<old stem>`, whatever the content change.**
- Lets through: a complete rewrite carried by a date-prefix rename. That is the case to block, and it would be easy to do on purpose. It would also exempt a rename that Git does not see as a rename at all, so `changelog` would say `added` where `verify` says renamed.
- Still blocks: every other honest rename (a topic renamed, a date corrected).
- Real case: all 15 exempt; the lane part passes.
- Useful only at adoption.

**d. Leave the rule and add an explicit declaration**: a record, approved by the owner, saying which specs were renamed and not built. For example a `docs/evidence/<new stem>.json` with a new mode such as `"renamed"`, a `from` path and a `source` naming the decision record; or an `agstd.toml` table listing the pairs.
- Lets through: whatever the owner declares, including a rewritten spec; the owner's approval is the only guard.
- Still blocks: every rename until someone writes the record. The adopter would have written 15 records and a decision record.
- Real case: passes once declared.
- Cost: a new evidence mode or config table changes `test_first_evidence`'s possible content and `--check-result`'s validation (`lane::consistent`), and needs its own fixtures. It is the heaviest option and the one most likely to be written wrong.

**e. Leave it, and document adoption as an accepted `incomplete`.**
- Lets through: nothing.
- Still blocks: every rename beside code, permanently. An adopter with undated specs cannot meet the merge gate ("a passing `agstd verify <base>` result", `agstd docs rules` step 10) for its adoption change, and must take an owner exception to merge it. That is what this repository did for its own `--root` bootstrap, though not for a rename.
- Real case: `incomplete`.

**f. Remove the cause: let specs that predate adoption keep their names** (the `BACKLOG.md` item "The dated-name rule cannot be excepted").
- How "predates adoption" is decided:
  - From history: a spec path present in the parent of the commit that first adds `agstd.toml`. This fails in a shallow clone, after a squash or rebase of the adoption, and records no owner decision. Not recommended.
  - As an exception: make the dated-name rule the sixth exceptable rule, with `scope` a glob over the old names and the usual `date`, `source` and `instead`. This fits the existing approval path (`agstd docs rules` steps 4 and 5).
- Lets through: nothing at `verify`; no spec is renamed or added.
- Still blocks: renames outside adoption (a topic or date changed), which still need evidence, and an adopter who chooses to rename anyway.
- Real case: the adopter would not have renamed, so no spec is added and the lane part passes.
- It changes `check` (C.5), the exception list and the rules text, so it is its own change. It adds to b; it does not replace it.

## Recommendation

**Option b at 50%**, using the same Git detection as `changelog` and `loosening`, with both paths directly under `docs/specs/` and named `<stem>.md`. Leave option f as its own backlog item.

Why:
- It makes a rename the same as an edit in place, which the rule already allows without evidence. It opens nothing that keeping the path does not already allow, and it stays stricter than that: a rename with a rewrite below 50% still fails closed.
- It would have let the real adoption pass the lane part: all 15 renames are at 87% or more. Whether the rest of that run passes was not re-run here; F14 reports every check `pass`.
- `verify`, `changelog` and `loosening` then agree on every rename, because they use one detection.
- It needs no new record, field, mode or schema.

The gap it leaves, a spec rewritten in place beside code needing no evidence, is older than this change. It is added to `BACKLOG.md` as its own item with this plan (open question 3).

How it works, for the spec:
- The "touches a path outside `docs/`" test keeps reading every changed path, the old path of a rename included. Otherwise a file renamed from `src/` into `docs/specs/` would hide the only path outside `docs/`.
- An `added` change, or a rename whose old path is not directly under `docs/specs/` as `<stem>.md`, needs evidence as today. A rename between two such paths does not.
- The detection is `diff-tree -M` at Git's default (50%), with the user's `diff.renames` setting unable to change it. If Git skips rename detection (for example past `diff.renameLimit`), each rename is a deletion and an addition again and fails closed. This makes `lane_changes` and `diff` one call, so the three commands cannot drift apart.
- No stderr line is added: an exempt rename is not a part that failed. The existing `lane evidence … is missing` line names only specs that still need evidence.

**Where the change is specified.** In a new spec, `docs/specs/2026-12-21-spec-renames.md`, that amends C.14's "Lane evidence" by reference, as `docs/specs/2026-12-21-verify-reasons.md` did. The Step 1 spec is approved and long; editing it would need the owner's approval again for that document (`agstd docs plan-to-spec` step 8). A short amendment keeps the change reviewable on its own. The cost is that a reader of C.14 has to know about two amendments; a later docs change could add a line under C.14 that lists them, with the owner's word.

## Dependencies

None outside this repository. The adopter's range is read only.

## Out of scope

- Option f (keeping undated names), `init`, hooks.
- An in-place rewrite of an approved spec needing evidence (`BACKLOG.md`, from this plan).
- `verify --root`, where there is no base and so no rename.
- Any change to `changelog` or `loosening` output.
- A version bump or release.

## Acceptance examples

Each is a range from a base whose `agstd.toml` has `workflow_lane` on and a suite check that passes.

1. Identical rename beside code: `git mv docs/specs/2026-12-10-greet.md docs/specs/2026-12-11-greet.md` plus a change to `src/greet.sh` → exit 0, `{"mode": "not_applicable", "reason": "no_spec_build"}`, no `lane evidence` line on stderr. (Outcome 1)
2. Rename with edits: the same rename, with one link line changed, at 50% similarity or more, plus a code change → exit 0, `no_spec_build`. (Outcome 1)
3. Rename beside a real new spec: one exempt rename and a new `docs/specs/2026-12-12-wave.md` with no evidence, plus code → exit 2, `{"mode": "undeclared"}`, stderr `verify: incomplete: lane evidence: docs/evidence/2026-12-12-wave.json is missing for docs/specs/2026-12-12-wave.md` and no line for the renamed spec. With valid evidence for the new spec → exit 0 and the evidence object. (Outcomes 1 and 2)
4. A rename used to hide a rewritten spec (failure example): the rename with the content replaced so that Git finds below 50% similarity, plus code → exit 2, `undeclared`, stderr names `docs/evidence/2026-12-11-greet.json is missing for docs/specs/2026-12-11-greet.md`, as today. (Outcome 2)
5. A plan replaced by a near-identical spec before code (fixture `verify/130`) → unchanged: exit 2, the missing line for the spec. (Outcome 2)
6. A move into `docs/specs/` from elsewhere: `git mv docs/drafts/greet.md docs/specs/2026-12-11-greet.md`, identical, plus code → exit 2, `undeclared`. And `git mv src/notes.md docs/specs/2026-12-11-notes.md` with no other change → exit 2, `undeclared`: the old path outside `docs/` still counts. (Outcome 2)
7. Rename out of the dated form into a subdirectory, `docs/specs/2026-12-10-greet.md` → `docs/specs/old/greet.md`, plus code → no evidence needed, as today (the new path is not a spec under C.14). (Outcome 4)
8. The adopter's shape: several renames from undated names to dated ones at 87% to 100%, with `agstd.toml`, hooks and code added in the same range → `no_spec_build` for the lane part. (Outcome 1)
9. `changelog` over a range with example 2's commit lists `renamed \`docs/specs/2026-12-10-greet.md\` -> \`docs/specs/2026-12-11-greet.md\``, as today, and `verify` treats it as a rename too. (Outcome 3)
10. Every existing fixture's expected result is unchanged. (Outcome 4)

## Open questions

1. **Which option?** Recommended: b at 50%, with f left as its own backlog item. Blocking.
2. **The threshold, if b.** Recommended: Git's default 50%, the one `changelog` and `loosening` use, rather than a stricter number that blocks link-fix renames (87% in the real case) and splits `verify` from `changelog`. Blocking.
3. **The in-place rewrite gap.** A spec whose text is replaced in place beside a code change needs no evidence today (scratch run above). It is added to `BACKLOG.md` with this plan. Recommended: leave it out of this change. Not blocking.
4. **Where the rule is written.** Recommended: a new spec that amends C.14 by reference, as verify-reasons did; the Step 1 spec is not edited. Blocking, because it decides which file the approval covers.

Answered by the owner on 2026-12-21: "Accept all". Each question takes its recommended answer: option b at Git's default 50%, with f left as its own backlog item; the in-place rewrite gap stays out of this change; a new spec amends C.14 by reference.
