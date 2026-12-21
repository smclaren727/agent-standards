# `init` adopts a repository, and a merge commit runs the hook

Status: Approved
Created: 2026-12-21
Approved: 2026-12-21 by the owner: "Approve the spec"

This spec amends the Step 1 spec, `docs/specs/2026-12-19-agstd-step1.md`: surface 1 (`agstd init`), C.1 (the forced failure), C.4 (`init`), C.5 rules 1 to 4 (`check`'s reserved paths and hooks) and C.11 step 4. Where they differ, this spec wins; everything else in the Step 1 spec, `docs/specs/2026-12-21-verify-reasons.md` and `docs/specs/2026-12-21-spec-renames.md` stands. Wherever the Step 1 spec says "nine files" or "both hooks", read the ten starter files and the hooks listed here. It comes from `docs/plans/2026-12-21-init-adopt.md` (answered by the owner on 2026-12-21: "Accept all").

## Outcome

`agstd init` in a repository that already has some of agstd's files writes the missing ones, leaves every present one byte for byte as it was, says which it wrote and which it kept, and says what `agstd check` will still ask of a kept file. A merge commit that Git makes without conflicts runs the same checks as `git commit`, so a failing static check refuses the merge. A repository adopted with two hooks keeps passing `check` and the hook, is warned that the merge hook is missing, and gets it by running `agstd init` again. A failure partway through `init` undoes only what that run wrote.

## Behaviour

### The starter files

Ten files, in this write order:

1. `.agstd-version`
2. `agstd.toml`
3. `AGENTS.md`
4. `docs/agstd.md`
5. `BACKLOG.md`
6. `ROADMAP.md`
7. `GLOSSARY.md`
8. `.githooks/pre-commit`
9. `.githooks/commit-msg`
10. `.githooks/pre-merge-commit`

Their bytes are the fixture tree `tests/fixtures/starter/tree/`, as C.4 (I1) says. The new file, `.githooks/pre-merge-commit`, is byte for byte the same as `.githooks/pre-commit`: it ends `exec agstd hook pre-commit "$@"`. Hooks are mode 0755, other files 0644. No new command or subcommand is added: Git runs `pre-merge-commit` for a merge it commits without conflicts (Git 2.24 and later), and `agstd hook pre-commit` checks the index Git hands it, which is the merge result.

A starter path is **present** when any filesystem entry is at that path in the work tree (not following a symlink at the path itself), and **missing** otherwise. A present path is **kept**: `init` never opens it for writing, renames over it or changes its mode.

### Preconditions

Checked before any write, in this order. Each prints C.1's single stderr line (`agstd: error: <message>`), exits 2 and writes nothing.

1. Not in a work tree: `not a Git repository`. (Unchanged.)
2. **Kind.** For each starter path in write order, first each folder on the path inside the work tree, outermost first (`docs` for `docs/agstd.md`; `.githooks` for the three hooks), then the path itself. The first of these that fails gives the message:
   - a folder that is a symlink: `<folder> is a symlink`;
   - a folder that exists and is not a directory: `<folder> is not a directory`;
   - the path is a symlink: `<path> is a symlink`;
   - the path is a directory: `<path> is a directory`;
   - the path is present and is neither a regular file, a symlink nor a directory (a FIFO, a socket): `<path> is not a regular file`.

   A folder that does not exist is not an error; it is created at the write.
3. **Executable.** For each present hook in write order: a hook whose owner execute bit is clear: `<path> is not executable`. Checked whether the other files are present or not, and with `--no-activate`.
4. **Readable.** For each present file that the todo tests below read (`AGENTS.md`, `BACKLOG.md`, the three hooks), in write order: one that cannot be read: `cannot read <path>: <reason>`, where `<reason>` is the operating system's message and is not fixed by this spec.
5. Unless `--no-activate`, a linked worktree; 6. `core.hooksPath` set elsewhere; 7. an active hook in the hooks directory. These are C.4's preconditions 4, 5 and 6, unchanged in wording and order.

C.4's precondition 2, "some but not all nine present" (I3), is removed. A repository with any set of starter files present is adopted.

### Writes

- Each missing starter path is written in write order, as C.4 writes a file today: through a temporary file in its folder, renamed into place only if the path is still absent, with its mode. A folder it needs is created and counted for rollback.
- Then, unless `--no-activate` or `core.hooksPath` is already `.githooks`, `git config --local core.hooksPath .githooks`, as today.
- A kept path is not a write.

### The todo tests

Each kept file below is read from the work tree, before any write, and gets at most one `todo:` line:

- `AGENTS.md`: when C.5 rule 6 (the link to `docs/agstd.md`) fails on its bytes: `todo: AGENTS.md: no Markdown link to docs/agstd.md`.
- `BACKLOG.md`: when C.5 rule 7 (the `## Deferred` heading) fails on its bytes: `todo: BACKLOG.md: no '## Deferred' heading`.
- `.githooks/pre-commit` and `.githooks/pre-merge-commit`: when their bytes do not contain `agstd hook pre-commit`: `todo: <path>: does not run agstd hook pre-commit`.
- `.githooks/commit-msg`: when its bytes do not contain `agstd hook commit-msg`: `todo: .githooks/commit-msg: does not run agstd hook commit-msg`.

The link and Deferred tests are `check`'s own rules on the same bytes, read as `check` reads them (invalid UTF-8 replaced, fences per C.5), and the text after `todo: ` is exactly the text after `fail: ` in `check`'s line. The hook test is a byte substring test; a hook that names the command anywhere, even in a comment, passes it. No other kept file is tested: `init` still makes no pin check and no config check (C.4).

A file `init` writes gets no todo test; the starter files pass all of them.

### stdout

On success, exit 0, stdout is, in order:

1. When at least one path is missing: one line per starter path in write order, `wrote <path>` or `kept <path>`. When none is missing: the single line `all agstd files present; none rewritten`.
2. `activated core.hooksPath = .githooks` when the run set the value.
3. The `todo:` lines, in write order of their paths.
4. When the run wrote at least one file: `next: stage these files, do each todo, then run agstd check --staged` if there is a `todo:` line, else `next: stage these files, then run agstd check --staged`. No `next:` line when no file was written.

stderr is empty on success. On any error, including a forced failure, stdout is empty, as today.

Examples, from an empty repository with activation:

```text
wrote .agstd-version
wrote agstd.toml
wrote AGENTS.md
wrote docs/agstd.md
wrote BACKLOG.md
wrote ROADMAP.md
wrote GLOSSARY.md
wrote .githooks/pre-commit
wrote .githooks/commit-msg
wrote .githooks/pre-merge-commit
activated core.hooksPath = .githooks
next: stage these files, then run agstd check --staged
```

From a repository with its own `AGENTS.md` (no link), `BACKLOG.md` (with `## Deferred`) and a `.githooks/pre-commit` that runs only a linter, with `--no-activate`:

```text
wrote .agstd-version
wrote agstd.toml
kept AGENTS.md
wrote docs/agstd.md
kept BACKLOG.md
wrote ROADMAP.md
wrote GLOSSARY.md
kept .githooks/pre-commit
wrote .githooks/commit-msg
wrote .githooks/pre-merge-commit
todo: AGENTS.md: no Markdown link to docs/agstd.md
todo: .githooks/pre-commit: does not run agstd hook pre-commit
next: stage these files, do each todo, then run agstd check --staged
```

From a fresh clone of an adopted repository, all ten tracked: `all agstd files present; none rewritten`, then the activation line. From a repository adopted with two hooks: nine `kept` lines and `wrote .githooks/pre-merge-commit` in write order, the activation line if set now, and `next: stage these files, then run agstd check --staged`.

### Rollback and the forced failure

C.1's forced failure stands: `AGSTD_TEST_FAIL_AFTER_WRITE=<N>` counts each file the run creates and the setting, in the order made; after the Nth it undoes them all and prints `agstd: error: forced failure after write <N>; rolled back`, exit 2. In addition:

- A kept file is not a write and is not counted. In an adoption run, write N is the Nth missing file in write order, and the setting follows the last of them.
- Rollback removes only files this run created and folders this run created. A folder that existed before the run (a project's `.githooks/` or `docs/`) stays, with everything else in it.
- After rollback every kept file, every other file in the work tree and the repository config file are byte for byte as before the run, with the same modes.
- In an empty repository the new hook is write 10 and the setting is write 11.

A real write error partway (not forced) is handled the same way: exit 2 with that error's message, and the same rollback.

### `check`

C.5 changes in three places:

- **Rule 1 (reserved case).** The reserved paths are the ten starter files and `ARCHITECTURE.md`.
- **Rule 2 (missing).** `AGENTS.md`, `docs/agstd.md`, the three records, `.githooks/pre-commit` and `.githooks/commit-msg` must exist, as today: `fail: <path>: missing`. A missing `.githooks/pre-merge-commit` is a warning, not a failure: `warn: .githooks/pre-merge-commit: missing; agstd init writes it`, placed among the `warn:` lines by path (C.5 output step 3). It does not count toward `check: <n> failed` and does not change the exit code.
- **Rules 3 and 4.** A present `.githooks/pre-merge-commit` is a hook like the other two: a symlink there is `fail: .githooks/pre-merge-commit: is a symlink`, and a clear owner execute bit is `fail: .githooks/pre-merge-commit: not executable`. Its contents are never compared.

The same applies to `check --staged` and therefore to `hook pre-commit`, which prints `check`'s lines (C.13); a warning does not change the hook's exit or its `hook: ok` line. `verify`'s `core` part counts failures only, so the warning does not change any verify result.

### A merge commit

With the hooks active and `.githooks/pre-merge-commit` present and executable, `git merge` that commits a merge without conflicts runs `agstd hook pre-commit` on the merge result before the commit:

- A failing static check or `check` rule: the hook exits 1 and Git refuses the merge (Git's exit 1, `Not committing merge; use 'git commit' to complete the merge.`). `HEAD` does not move. Git leaves the merge in progress, as it does for any refused merge.
- All passing: the merge commit is made, and `commit-msg` runs on its message as today.
- A merge with conflicts is committed by `git commit`, which runs `pre-commit` as today.

`agstd hook pre-commit` itself is unchanged.

### Documents

- `src/docs/setup-demo.md`, step 8: after the `real git commit` row, the merge entry point. On a throwaway branch, commit one break that `check --staged` refuses with `git commit --no-verify` (the only `--no-verify` commit in the procedure), switch back, and run `git merge --no-ff -m "Merge branch '<branch>'" -m "chore: demonstrate the merge hook" <branch>`. Git must exit 1, `HEAD` must not move, and the output must show the rule's line. Then `git merge --abort` and delete the branch. Add a row `real git merge` with the refusal.
- `README.md`, "Start in a repository": `init` writes the ten files (a third hook in the table), keeps any already present, and prints what `check` will ask of them. The paragraph on partial sets and the by-hand workaround are removed. The commands table says `init` writes the missing starter files.
- `tests/fixtures/README.md`: "the exact nine files" becomes the starter files `agstd init` writes.
- This repository is a repository adopted with two hooks. The change adds `.githooks/pre-merge-commit` here, written by the new `agstd init`.

## Failure cases

- A starter path that is a directory: precondition 2, `<path> is a directory`, exit 2, nothing written. The same for a symlink, a symlinked folder, a folder that is a file, or a special file, each with its message.
- Two problems at once (a directory at `AGENTS.md` and a non-executable `.githooks/pre-commit`): the first precondition in the order above wins (`AGENTS.md is a directory`).
- A present hook not executable while other starter files are missing: precondition 3, `<path> is not executable`, nothing written.
- A kept `AGENTS.md`, `BACKLOG.md` or hook that cannot be read: precondition 4, nothing written.
- A kept `AGENTS.md` with no link inside an unclosed fence, or a `BACKLOG.md` whose only `## Deferred` is inside a fence: the todo line, since `check` would fail it.
- A kept `AGENTS.md` over 8,192 bytes, a kept `.agstd-version` naming another version, a kept `agstd.toml` that is invalid, a kept `docs/agstd.md` that differs from the generation: no todo line; `init` does not test them, and `check` reports them.
- A missing path appearing between the preconditions and its write (another process creates it): the no-clobber rename fails, exit 2 with that error, rollback as above, and the other process's file is untouched.
- `core.hooksPath` pointing elsewhere, a linked worktree, an active hook in `.git/hooks`: unchanged, exit 2 unless `--no-activate`.
- A merge run with `git merge --no-verify`: Git skips `pre-merge-commit` and `commit-msg`, as `git commit --no-verify` skips its hooks. `verify` still runs every check before merge.
- Git older than 2.24: it ignores `pre-merge-commit`, and merges behave as today.
- `git cherry-pick` and `git revert`: Git runs no content hook for them; unchanged (`BACKLOG.md`).
- A `.githooks/pre-merge-commit` written but not staged: `check --staged` and the hook still print the missing warning until it is staged (as for any untracked file, `BACKLOG.md`, "`check` calls an untracked file missing").

## Scope

May change:

- `src/write.rs`: `STARTER` (ten entries), `init` (preconditions, writes, todo tests, stdout).
- `src/check.rs`: the reserved list it takes from `STARTER`, rule 2's warning, rules 3 and 4 for the new hook; and only as far as `init` needs to call the link and Deferred tests.
- `tests/fixtures/starter/tree/.githooks/pre-merge-commit`: new, mode 0755.
- `tests/fixtures/README.md`, `README.md`, `src/docs/setup-demo.md`: as "Documents" says.
- `.githooks/pre-merge-commit`: new in this repository.
- `BACKLOG.md`: remove the items "`init` cannot adopt a repository that has some of the nine files" and "A local merge commit skips the static checks".
- Fixtures: new cases in `tests/fixtures/init/` from 32, `tests/fixtures/check/` from 109 and `tests/fixtures/hook-pre-commit/` from 119; and these existing cases, as the owner approved in the plan:

| Fixture | Change |
|---|---|
| `init/01`, `02`, `03`, `13`, `15`, `17` | `wrote .githooks/pre-merge-commit` and the `next:` line; the file in `changes`, `[files]` and `[modes]` |
| `init/22` | `AGSTD_TEST_FAIL_AFTER_WRITE` 11 becomes 12; the same additions |
| `init/04`, `05`, `06`, `24`, `26` | `all nine files present; none rewritten` becomes `all agstd files present; none rewritten` |
| `init/07` | exit 0: `wrote ROADMAP.md`, `wrote GLOSSARY.md`, `kept` for the other eight, the `next:` line |
| `init/08` | exit 0: nine `wrote` lines and `kept AGENTS.md`, `todo: AGENTS.md: no Markdown link to docs/agstd.md`, the `next:` line |
| `init/25` | stays exit 2; stderr `agstd: error: AGENTS.md is a directory` |
| `init/21`, `29` | `AGSTD_TEST_FAIL_AFTER_WRITE` 10 becomes 11; `21`'s description says write 11 is the setting |
| `hook-pre-commit/72-first-commit-unborn-branch` | `STAGED 12`; "12 paths" in the description |
| `hook-pre-commit/82-bootstrap-init-then-commit-the-nine-files` | the `init` output above and the new file in `changes`; description says ten. The folder name is kept |
| `loosening/01`, `02`, `16` | a `[rule_change] added .githooks/pre-merge-commit (effect=unknown): hook added` item, in path order after `.githooks/pre-commit`; `loosening (8 items)` in `01` |
| `check/02-after-init-pin-config-staged` | `warn: .githooks/pre-merge-commit: missing; agstd init writes it` before the `fail:` lines; still `check: 7 failed`, exit 1 |
| `check/03-after-init-all-staged` | description only |

Must not change: any other fixture's expected result or input; the rules text and `docs/agstd.md`; `src/hook.rs`; `src/verify.rs` and `src/verify/`; `src/loosening.rs`; `upgrade`'s behaviour and its fixtures; the result schema; `docs/specs/2026-12-19-agstd-step1.md` and the two other specs; the version (`v0.1.0`).

## Out of scope

- `cherry-pick` and `revert` committing with no content hook (`BACKLOG.md`).
- Making a missing merge hook a failure, and a version bump (`BACKLOG.md`).
- `upgrade` writing hooks.
- A spec rewritten in place passing `verify` with no evidence (`BACKLOG.md`).
- `check` calling an untracked file missing (`BACKLOG.md`).
- Repositories whose hooks live elsewhere (`core.hooksPath` set to `.husky`): unchanged.
- Editing `AGENTS.md` or `BACKLOG.md` for the user.

## Acceptance criteria

Each runs `agstd init` in a fresh repository unless it says otherwise.

1. An empty repository: exit 0, the ten `wrote` lines in write order, the activation line, `next: stage these files, then run agstd check --staged`; the ten files equal the starter tree, hooks 0755, others 0644; `core.hooksPath` is `.githooks`.
2. `AGENTS.md` without the link and `BACKLOG.md` with `## Deferred` present, `--no-activate`: exit 0; `wrote` for the other eight and `kept` for those two, in write order; `todo: AGENTS.md: no Markdown link to docs/agstd.md`; the `next:` line with "do each todo"; `AGENTS.md` and `BACKLOG.md` byte-identical; no config change.
3. `BACKLOG.md` without `## Deferred` kept: `todo: BACKLOG.md: no '## Deferred' heading`.
4. One present, `AGENTS.md` with a link to `docs/agstd.md`: exit 0, nine `wrote`, one `kept`, no `todo:` line, `next: stage these files, then run agstd check --staged`.
5. Seven present (an adopted repository with `ROADMAP.md` and `GLOSSARY.md` removed, the `init/07` shape): exit 0, `wrote ROADMAP.md` and `wrote GLOSSARY.md`, eight `kept`.
6. `.githooks/` holding the project's executable `pre-push` and a `pre-commit` that runs only a linter: `wrote .githooks/commit-msg`, `wrote .githooks/pre-merge-commit`, `kept .githooks/pre-commit`, `todo: .githooks/pre-commit: does not run agstd hook pre-commit`; `pre-push` and `pre-commit` byte-identical with their modes; with activation, `core.hooksPath` is `.githooks`.
7. A kept hook that runs agstd and more (the `init/26` content): no `todo:` line for it. A kept `commit-msg` without `agstd hook commit-msg`: `todo: .githooks/commit-msg: does not run agstd hook commit-msg`.
8. A repository adopted with two hooks (nine present and committed, hooks active): `agstd check` exits 0 and prints `warn: .githooks/pre-merge-commit: missing; agstd init writes it` before `check: ok`; `agstd init` prints nine `kept` lines and `wrote .githooks/pre-merge-commit` in write order, then `next: stage these files, then run agstd check --staged`; after `git add`, `check --staged` prints no warning.
9. All ten present, hooks inactive: `all agstd files present; none rewritten`, then the activation line; only the repository config file changes.
10. A merge refused: hooks active, a static check `sh -c 'test ! -e bad'`, branch `side` adds `bad` (committed without hooks), `main` has moved on; `git merge --no-ff -m "Merge branch 'side'" -m "feat: bring in side" side` exits 1, `HEAD` is unmoved, and the output includes `run no-bad: fail, exit 1 (unconfined)` and `hook: 1 failed`.
11. The same merge with a check that passes: exit 0 and a merge commit with two parents.
12. A merge refused by a `check` rule rather than a configured check (the branch adds `docs/plans/notes.md` with `workflow_lane` on): Git exits 1, `HEAD` unmoved, output includes `fail: docs/plans/notes.md: not named YYYY-MM-DD-topic.md`.
13. Failure partway: `AGENTS.md` present, `AGSTD_TEST_FAIL_AFTER_WRITE=4`: exit 2, `agstd: error: forced failure after write 4; rolled back`, stdout empty, no change at all (`docs/` removed, `AGENTS.md` byte-identical).
14. Failure at the setting in an adoption run: an existing `.githooks/` with the project's `pre-push`, `AGENTS.md` present, N set to the setting's write (9 files written, so N=10): exit 2, the rolled-back line, no change at all: `.githooks/` and `pre-push` kept, the hooks the run wrote removed, the config file's bytes restored.
15. Empty repository, `AGSTD_TEST_FAIL_AFTER_WRITE=11`: the setting is write 11; exit 2, no change. With 12: exit 0 as criterion 1.
16. A directory at `AGENTS.md`: exit 2, `agstd: error: AGENTS.md is a directory`, no change. A symlink at `AGENTS.md`: `AGENTS.md is a symlink`. A symlink `docs`: `docs is a symlink`. A regular file `.githooks`: `.githooks is not a directory`. Each with no change.
17. `AGENTS.md` present and `.githooks/pre-commit` present with mode 0644: exit 2, `agstd: error: .githooks/pre-commit is not executable`, no change; the same with `--no-activate`.
18. A directory at `AGENTS.md` and a non-executable `.githooks/pre-commit`: `AGENTS.md is a directory`.
19. `check` on a tree whose `.githooks/pre-merge-commit` is mode 0644: `fail: .githooks/pre-merge-commit: not executable`, exit 1; a symlink there: `fail: .githooks/pre-merge-commit: is a symlink`; a path differing only in case (`.githooks/Pre-Merge-Commit`): `fail: .githooks/Pre-Merge-Commit: differs only in case from .githooks/pre-merge-commit`.
20. The hook in a repository without the merge hook staged: the warning line among `check`'s lines, `hook: ok`, exit 0.
21. Every existing fixture not in the Scope table passes with its expected result and input unchanged; those in the table match the table.

## Map rows

None: the repository has no `ARCHITECTURE.md`.
