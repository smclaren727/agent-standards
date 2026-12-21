# Plan: `init` adopts a repository, and a merge commit runs the hook

Created: 2026-12-21

## Source

Not a `ROADMAP.md` item. The owner chose two `BACKLOG.md` items from the first adoption, to be built as one change because both alter the set of files `init` writes:

> **`init` cannot adopt a repository that has some of the nine files.** A repo with its own `AGENTS.md` or `BACKLOG.md` gets `<k> of 9 agstd files present` and exit 2 (spec C.4, I3; fixtures `init/07`, `init/08`). […] Wanted: write the missing files, leave present ones alone, say what `check` will then ask.

> **A local merge commit skips the static checks.** For a merge without conflicts Git runs `pre-merge-commit`, not `pre-commit`, and `init` installs only `pre-commit` and `commit-msg`, so `git merge --no-ff` runs no `check` and no static check. […] Reported by the adopter; not reproduced here.

## Outcome

1. `agstd init` in a repository that already has some of agstd's files writes the missing ones, leaves every present one byte for byte as it was, and says which it wrote and which it kept.
2. It says what `agstd check` will still ask of a kept file, so the user knows what to edit by hand.
3. A merge commit that Git makes without conflicts runs the same checks as `git commit`: a failing static check refuses the merge.
4. A repository adopted at v0.1.0 with two hooks keeps passing `check` and the hook, is told the merge hook is missing, and gets it by running `agstd init` again.
5. A failure partway through `init` undoes only what that run wrote.

## Today

Run in scratch repositories with `agstd` v0.1.0 (this commit, `0567031`) and Git 2.54.0 on macOS.

- **Problem 1, reproduced.** A repository with only its own `AGENTS.md` and `BACKLOG.md`: `agstd init --no-activate` prints `agstd: error: 2 of 9 agstd files present; missing: .agstd-version, agstd.toml, docs/agstd.md, ROADMAP.md, GLOSSARY.md, .githooks/pre-commit, .githooks/commit-msg`, exits 2 and writes nothing. This is C.4 precondition 2 (I3), pinned by `init/07`, `init/08` and `init/25`. The README's workaround is to copy the missing files from a scratch repository by hand.
- **Problem 2, reproduced.** After `agstd init`, a static check `sh -c 'test ! -e bad'`, and a branch `side` that adds `bad` (committed with `--no-verify`): `git merge --no-ff -m "Merge branch 'side'" -m "feat: bring in side" side` exits 0 and makes the merge commit with `bad` in it. `agstd hook pre-commit` run by hand on the same index prints `run no-bad: fail, exit 1 (unconfined)` and exits 1. Git did run `commit-msg` for the merge (a merge message without a header on its first body line was refused), but nothing ran on the content.
- **The fix, tried by hand.** With `.githooks/pre-merge-commit` holding the same bytes as `.githooks/pre-commit` (it runs `exec agstd hook pre-commit "$@"`), the same merge prints the hook's lines, ending `hook: 1 failed`, and Git exits 1 with `Not committing merge; use 'git commit' to complete the merge.` `HEAD` does not move and the merge stays in progress. `agstd hook pre-commit` needs no change: it read the merge's index correctly. Git has run `pre-merge-commit` since 2.24; older Git ignores the file.
- **Found while reproducing: `cherry-pick` and `revert` run no content hook.** `git cherry-pick side` and `git revert` each committed `bad` with the check failing and no hook output. Git does not run `pre-commit` for them. That is the same false line in the rules file, but a separate gap with no hook to install; it goes to `BACKLOG.md` with this plan and is out of scope here.
- **What the starter tree feeds outside `init/`.** With a third hook file added to `tests/fixtures/starter/tree/` and today's binary, the whole pack ran 612 jobs and 4 mismatched: `hook-pre-commit/72-first-commit-unborn-branch` (it prints the staged count, 11 becomes 12) and `loosening/01-root-first-adoption`, `loosening/02-root-first-adoption-json` and `loosening/16-base-without-config-json` (each gains a `hook added` item for the new file). Every other group passed unchanged, `verify/` included.

## Constraints

- The Step 1 spec, `docs/specs/2026-12-19-agstd-step1.md`: surface 1 and C.4 (`init`), C.1 (the forced failure for rollback), C.5 rules 1 to 4 (the reserved paths and the hooks), C.10 (`upgrade` reads only the pin, the config, the rules file and named sources), C.11 (bootstrap).
- `AGENTS.md` and the three records are the project's own files. `check` already says what they need (C.5 rules 6 and 7).
- The repository is public: no private repository name, host name or local path goes into a tracked file or commit message.
- No change to the result schema, `result_digest`, the rules text (`docs/agstd.md` generation), the config format or exit codes.
- Out of this change: a spec rewritten in place passing `verify` with no evidence (`BACKLOG.md`).

## Questions and options

### a. A repository with some of the files

**a1. Plain `init` writes the missing files and leaves the present ones alone.** "Some present" stops being a precondition failure; "all present" becomes the case with nothing to write.
- Cost: `init/07`, `init/08` and `init/25` change their expected result. A checkout where someone deleted an agstd file (the `init/07` shape: `ROADMAP.md` and `GLOSSARY.md` removed) now gets starter copies back instead of a refusal. They are new files the run names, never overwrites, and `check` requires them anyway.
- Benefit: one command for a new repository, an adopting one, a fresh clone and a v0.1.0 repository that lacks the merge hook (question d).

**a2. A flag, `init --adopt`, that does a1; plain `init` keeps today's refusal**, with `; use --adopt` added to its message.
- Cost: a second way to run `init`, in the README, the spec and the fixtures; every adopter's first run still fails once. The refusal protects nothing that a1 risks, since neither form overwrites a file. `init/07`, `08` and `25` change anyway (their message gains the hint).
- Benefit: the user says out loud that the repository is not empty.

**Recommendation: a1.** The refusal exists only to avoid touching existing files, and a1 never touches them.

### b. A kept `AGENTS.md` without the link, or a kept `BACKLOG.md` without `## Deferred`

**b1. `init` edits them**: append a link line to `AGENTS.md` and a `## Deferred` heading to `BACKLOG.md`.
- Cost: agstd writes into the project's own instructions. Appending is not always enough: text after an unclosed code fence is still inside the fence (C.5 rule 7 and the link rule read fences), and the added bytes can push `AGENTS.md` over its 8,192-byte cap. Rollback must restore the old bytes (the machinery exists: `Undo::Replaced`). Each edit needs fixtures for those edges.

**b2. `init` leaves them alone and prints what `check` will ask for**, using `check`'s own rule and message text for the link (rule 6) and the Deferred heading (rule 7), read from the working tree file.
- Cost: one manual edit per file, which the output names exactly. `init` reads two files it did not read before.

**b3. `init` says nothing, and the user runs `check`.**
- Cost: the user learns of it only at the first commit, as a hook failure.

**Recommendation: b2.** The project keeps authorship of its own files, and the printed line is the same text `check` will print, so the two cannot disagree.

### c. An existing `.githooks/` with the project's own hooks

The cases, with what a1 and b2 give:
- **Other hooks in `.githooks/`** (a `pre-push`, say), agstd's missing: agstd's are written beside them and the others are untouched. Activation sets `core.hooksPath` to `.githooks` as today; a project already using that folder has it set.
- **One of agstd's hook names present with the project's content** (a `pre-commit` that runs a linter): kept, not rewritten (I6 already says hook contents are not compared).
- **A present hook not executable**: today this is checked only when all nine are present (precondition 3, `init/09`, `10`, `28`).
- **`core.hooksPath` pointing elsewhere** (`.husky`): unchanged, exit 2 unless `--no-activate` (precondition 5).

Options for a kept hook with the project's content:
- **c1. Keep it and say nothing more than `kept`.** Cost: agstd's hook is not wired in, so the static checks never run, and the user may not notice.
- **c2. Keep it, and print a line when its bytes do not contain the text `agstd hook pre-commit` (for `pre-commit` and `pre-merge-commit`) or `agstd hook commit-msg` (for `commit-msg`).** Never refuses, never edits. Cost: a substring test, which a hook could satisfy in a comment; it is a reminder, not a check. `init/26` (a project hook that runs agstd and then `echo ours`) contains the text and is unchanged.
- **c3. Refuse unless every present hook is agstd's own bytes.** Cost: blocks the legitimate wrapper of `init/26`.
- **c4. Chain: move the project's hook aside and write agstd's to call it.** Cost: edits and renames the project's files; most complex; not asked for.

For a present hook that is not executable: check it whenever that hook is present, not only when all are present (exit 2, `<path> is not executable`, nothing written). Git skips a non-executable hook with only a hint, so writing the rest would leave a repository that looks adopted and checks nothing.

**Recommendation: c2, and the executable test for every present hook.**

### d. The merge hook

**The file.** A third hook, `.githooks/pre-merge-commit`, mode 0755, byte for byte the same as `.githooks/pre-commit`: it runs `exec agstd hook pre-commit "$@"`. No new `agstd hook` subcommand: the reproduction shows `hook pre-commit` already does the right thing on a merge's index. It is written last of the files, after `.githooks/commit-msg`, so writes 1 to 9 keep their current order and the setting becomes write 11.

**`check` and a repository without it.** Three options:
- **d1. `check` requires it, like the other two hooks** (C.5 rule 2, `fail: .githooks/pre-merge-commit: missing`). Cost: every repository adopted at v0.1.0, this one included, fails `check`, the hook and `verify` the moment it installs the new binary, with the pin unchanged, until it runs `agstd init` and commits the file. That is a breaking change behind an unchanged version.
- **d2. It is a reserved path, but a missing one is a warning**: `warn: .githooks/pre-merge-commit: missing; agstd init writes it`. When present, the case rule (1), the symlink rule (3) and the executable rule (4) apply to it as to the other hooks. Cost: a repository can keep committing without it, with a warning on every `check` and hook run. Nothing that passes today fails.
- **d3. d1 with a version bump to v0.2.0, and `upgrade` writes the missing hook.** Cost: about 227 tracked files name `v0.1.0` (144 of them `verify/` fixtures, plus `rules/`, `docs/`, `upgrade/`, `changelog/` and the evidence files); every adopter's rules file changes header and must be regenerated; and `upgrade` would start writing a hook, which C.10 says it never inspects (it reads only the pin, the config, the rules file and named sources), with new cut cases for U1.

**Recommendation: d2, with no version bump.** v0.1.0 is not published; the two changes merged today also changed behaviour under the same pin. This change keeps the rules text, the config, the result schema and every existing pass unchanged, so a repository on two hooks keeps working and is told how to finish. Making the missing hook a failure belongs with the first version bump; if d2 is chosen, that goes to `BACKLOG.md` with the answers.

**What happens to "nine files", place by place:**
- *Step 1 spec.* Surface 1 ("Writes nine files", "All nine present", "all nine staged"), C.4 (the file list, preconditions 2 and 3, the write order, the all-present output), C.5 rules 1 ("the nine starter files") and 2 ("both hooks"), C.11 step 4. Not edited: the new spec amends them by reference (see "Where it is specified").
- *README.* "This writes nine files", the file table (a third hook), the paragraph on partial sets and the by-hand workaround (removed, step 4 of the brief), and the commands table ("Writes the nine files").
- *Docs topics* (`src/docs/`). None names the file count or the hook list. `setup-demo` step 8 makes a real `git commit` the entry point for the commit rules; a merge row (a `git merge --no-ff` with a break on the merged branch, Git exit 1) shows the new hook through its real entry point. Recommended: add that row.
- *`init` output.* `all nine files present; none rewritten` becomes `all agstd files present; none rewritten`, with no count, so a later file does not change it again. `wrote .githooks/pre-merge-commit` joins the write lines.
- *Fixtures.* Listed below.
- *Starter tree.* `tests/fixtures/starter/tree/.githooks/pre-merge-commit` added; `tests/fixtures/README.md` ("the exact nine files") updated; `STARTER` in `src/write.rs` grows to ten.
- *`upgrade`.* Unchanged: it does not read or write hooks. The route for a v0.1.0 repository is `agstd init`, which under a1 writes only the missing hook.
- *A repository adopted at v0.1.0 with two hooks.* `check` and the hook pass with the d2 warning. `agstd init` prints `kept` for the nine and `wrote .githooks/pre-merge-commit`; committing that file ends the warning. `agstd loosening` lists it as `hook added` (any `.githooks/` path is a rule change today). This repository is such a repository: the change adds the file here by running the new `init`.

### e. A starter path that is a directory or a symlink

Today "present" means any entry (C.4), so a directory at `AGENTS.md` counts toward "1 of 9" (`init/25`), and a symlinked parent (`docs` or `.githooks`) fails only partway through the writes, inside `Transaction::write`, and rolls back.

- **e1. Refuse before any write**: a starter path that is a directory (`<path> is a directory`) or a symlink (`<path> is a symlink`), or a parent folder in the repository (`docs`, `.githooks`) that is a symlink (`<dir> is a symlink`) or not a directory (`<dir> is not a directory`). Exit 2, nothing written. Cost: a repository whose `AGENTS.md` is a symlink must fix it before `init` runs at all, including a fresh clone of one already adopted; `check` already fails a symlink at that path (rule 3) and the pin and config readers reject one, so such a repository cannot commit today either.
- **e2. Keep it, write the rest, and print what `check` will say** (`is a symlink`, or `missing` for a directory). Cost: `init` reports success on a repository that cannot pass `check`; the pin and config as symlinks make every later command exit 2.
- **e3. e2 for a symlink, e1 for a directory.**

**Recommendation: e1.** Present then means a regular file, and every case `init` cannot finish is refused before it writes anything. `init/25` stays exit 2 with the message `AGENTS.md is a directory`.

### f. What the run prints

Recommended stdout, exit 0:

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
activated core.hooksPath = .githooks
todo: AGENTS.md: no Markdown link to docs/agstd.md
todo: BACKLOG.md: no '## Deferred' heading
todo: .githooks/pre-commit: does not run agstd hook pre-commit
next: stage these files, do each todo, then run agstd check --staged
```

- One line per starter path in write order: `wrote <path>` or `kept <path>`.
- `activated core.hooksPath = .githooks` when it set the value, as today.
- A `todo:` line per kept file that `check` will fail (b2) or per kept hook that does not run agstd (c2), in write order. For the link and the Deferred heading the text after `todo: ` is exactly `check`'s `fail:` text.
- A `next:` line whenever the run wrote a file. It does not appear when all files are present.
- All present: `all agstd files present; none rewritten`, then the activation line if it set the value, and any `todo:` lines (for an existing repository these come only from a hook not running agstd).

The `kept` lines make a ten-line listing for a v0.1.0 repository that only lacks the merge hook. The alternative, printing only `wrote` lines and a `kept: <n> files` summary, is shorter but does not say which files were left alone.

## Rollback

- Kept files are never opened for writing, so a forced failure or a real write error undoes only this run's writes: the files it created, the folders it created, and the setting. A folder that existed before (a project's `.githooks/` or `docs/`) stays, as `init/20` shows today.
- `AGSTD_TEST_FAIL_AFTER_WRITE=<N>` counts only writes made. In an adoption run, N indexes the missing files in write order, then the setting. C.1 already says this; the new spec makes it explicit.
- In an empty repository the tenth write is the new hook and the setting is the eleventh. So:
  - `init/18` (N=3), `init/19` (N=5), `init/20` (N=5): unchanged.
  - `init/21` (N=10, "write 10 is the setting") and `init/29` (N=10, restore the config's bytes): their expected result would still pass, but they would fail at the new hook file and never write the setting, so they would no longer test what they say. Change N to 11 and the description of `21`.
  - `init/22` (N=11, "beyond the writes"): N=11 is now the setting, so it fails. Change N to 12, and add the new hook to its expected lines and files.
  - `init/30` and `init/31` (all present, N=1 is the setting): unchanged, since the starter tree they copy gains the hook too.
- New: an adoption run that fails partway (some files written, the kept ones and an existing folder untouched), and one that fails at the setting.

## Fixtures whose expected result changes

Each needs the owner's word. None is deleted.

| Fixture | Change | Why |
|---|---|---|
| `init/01`, `02`, `03`, `13`, `15`, `17` | `wrote .githooks/pre-merge-commit` line; the file in `changes`, `[files]` and `[modes]` | d |
| `init/04`, `05`, `06`, `24`, `26` | `all nine files present` becomes `all agstd files present` | f |
| `init/07` | exit 2 becomes exit 0: writes `ROADMAP.md` and `GLOSSARY.md`, keeps the rest | a1 |
| `init/08` | exit 2 becomes exit 0: writes nine, keeps `AGENTS.md`, `todo:` for the link | a1, b2 |
| `init/25` | stays exit 2; message becomes `AGENTS.md is a directory` | e1 |
| `init/21`, `29` | input `AGSTD_TEST_FAIL_AFTER_WRITE` 10 becomes 11; `21`'s description | rollback |
| `init/22` | input 11 becomes 12; expected lines and files gain the hook | rollback |
| `hook-pre-commit/72-first-commit-unborn-branch` | `STAGED 11` becomes `STAGED 12`; description "11 paths" | starter tree |
| `hook-pre-commit/82-bootstrap-init-then-commit-the-nine-files` | `init` output and `changes` gain the hook; its description says "nine" (the folder name too: keep it, or rename to `…-the-starter-files`) | d |
| `loosening/01`, `02`, `16` | a `hook added` item for `.githooks/pre-merge-commit`; `loosening (7 items)` becomes 8 | starter tree |
| `check/02-after-init-pin-config-staged` | gains `warn: .githooks/pre-merge-commit: missing; agstd init writes it` | d2 |
| `check/03-after-init-all-staged` | description only ("all nine staged") | wording |

Unchanged: `init/09`, `10`, `11`, `12`, `14`, `16`, `18`, `19`, `20`, `23`, `27`, `28`, `30`, `31`, and every other group (the probe above, plus `check/02` reasoned by hand since today's binary does not know the third hook).

Under d1 instead of d2, `check/02` would gain a `fail:` line and `check: 8 failed`. Under a2, `init/07` and `08` would stay exit 2 with a changed message.

## Where it is specified

In a new spec, `docs/specs/2026-12-21-init-adopt.md`, that amends surface 1, C.1, C.4, C.5 rules 1 to 4 and C.11 of the Step 1 spec by reference, as the verify-reasons and spec-renames specs did. The Step 1 spec is not edited.

## Dependencies

None outside this repository. Git 2.24 or later for the merge hook to run.

## Out of scope

- `cherry-pick` and `revert` committing with no content hook (`BACKLOG.md`, from this plan).
- Making a missing merge hook a failure, and a version bump (to `BACKLOG.md` with the answers, if d2 is chosen).
- `upgrade` writing hooks.
- A spec rewritten in place passing `verify` with no evidence (`BACKLOG.md`).
- `check` calling an untracked file missing (`BACKLOG.md`); the d2 warning has the same limit while the new hook is written but not staged.
- Repositories whose hooks live elsewhere (`core.hooksPath` set to `.husky`): unchanged, `--no-activate`.

## Acceptance examples

1. `AGENTS.md` (no link) and `BACKLOG.md` (with `## Deferred`) present; `agstd init --no-activate` → exit 0; `wrote` for the other eight in write order, `kept AGENTS.md`, `kept BACKLOG.md`, `todo: AGENTS.md: no Markdown link to docs/agstd.md`, the `next:` line; both files byte-identical. (Outcomes 1, 2)
2. One present: `AGENTS.md` with the link → exit 0, nine `wrote` lines, one `kept`, no `todo:`. (Outcome 1)
3. Seven present (`init/07`: an agstd repository with `ROADMAP.md` and `GLOSSARY.md` removed) → exit 0, writes those two, keeps eight. (Outcome 1)
4. `.githooks/` holds the project's `pre-push` and a `pre-commit` that runs only a linter, both executable → writes `commit-msg` and `pre-merge-commit`, `kept .githooks/pre-commit`, `todo: .githooks/pre-commit: does not run agstd hook pre-commit`; `pre-push` untouched; with activation, `core.hooksPath` is `.githooks`. (Outcomes 1, 2)
5. A v0.1.0 repository (nine present, two hooks): `agstd check` → exit 0 with `warn: .githooks/pre-merge-commit: missing; agstd init writes it`; `agstd init` → `kept` for nine, `wrote .githooks/pre-merge-commit`; staged and committed, the warning is gone. (Outcome 4)
6. A merge refused: a static check `sh -c 'test ! -e bad'`, branch `side` adds `bad`, `git merge --no-ff -m "Merge branch 'side'" -m "feat: bring in side" side` → Git exit 1, `HEAD` unmoved, stderr holds `run no-bad: fail, exit 1 (unconfined)` and `hook: 1 failed`. The same merge with a passing check → exit 0 and a merge commit. (Outcome 3)
7. Failure partway: `AGENTS.md` present, `AGSTD_TEST_FAIL_AFTER_WRITE=4` → exit 2, `forced failure after write 4; rolled back`; no change at all, `docs/` removed, `AGENTS.md` byte-identical. The same run with an existing `.githooks/pre-push` and N at the setting → exit 2, the hook files written by the run removed, `.githooks/` and `pre-push` kept, the config's bytes restored. (Outcome 5)
8. Failure example: `AGENTS.md` and a non-executable `.githooks/pre-commit` present → exit 2, `.githooks/pre-commit is not executable`, nothing written. (Outcome 1)
9. Failure example: a directory at `AGENTS.md` → exit 2, `AGENTS.md is a directory`, nothing written; a symlink `docs` → exit 2, `docs is a symlink`, nothing written. (Outcome 1)
10. Every fixture not in the table above keeps its expected result. (Outcome 4)

## Open questions

1. **a. Missing files.** Recommended: a1, plain `init` writes them. Blocking.
2. **b. `AGENTS.md` and `BACKLOG.md`.** Recommended: b2, never edit; print `check`'s text as `todo:` lines. Blocking.
3. **c. Existing hooks.** Recommended: c2, keep and remind when a kept hook does not run agstd; check every present hook is executable. Blocking.
4. **d. The merge hook.** Recommended: `.githooks/pre-merge-commit` with the `pre-commit` bytes; d2, a missing one is a `warn:`; no version bump; `upgrade` unchanged; a merge row in `setup-demo`. Blocking.
5. **e. Directories and symlinks.** Recommended: e1, refuse before any write. Blocking.
6. **f. Output.** Recommended: the format above, including `all agstd files present; none rewritten`. Blocking.
7. **Fixture changes.** The table above, including the `AGSTD_TEST_FAIL_AFTER_WRITE` inputs of `init/21`, `22` and `29`, and whether to rename `hook-pre-commit/82`'s folder (recommended: keep the name, change the description). Blocking: changing a fixture needs the owner's word.
8. **Where the rule is written.** Recommended: a new spec amending the Step 1 spec by reference. Blocking, because it decides which file the approval covers.

Answered by the owner on 2026-12-21: "Accept all". Each question takes its recommended answer: a1, plain `init` writes the missing files; b2, `AGENTS.md` and `BACKLOG.md` are never edited and `init` prints `check`'s text as `todo:` lines; c2, a kept hook that does not run agstd gets a reminder, and every present hook must be executable; d, `.githooks/pre-merge-commit` with the `pre-commit` bytes, a missing one is a `warn:` (d2), no version bump, `upgrade` unchanged, a merge row in `setup-demo`; e1, a directory or symlink at a starter path, or a symlinked or non-directory parent, is refused before any write; f, the output above; the fixture changes in the table, with `hook-pre-commit/82` keeping its folder name; a new spec amends the Step 1 spec by reference.
