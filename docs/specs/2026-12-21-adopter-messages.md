# Messages that help someone adopting agstd

Status: Approved
Created: 2026-12-21
Approved: 2026-12-21 by the owner: "Approve the spec"
Amended: 2026-12-21, the suggested command in item 4 is `git add :/<path>`, which names the same file from any folder. Approved 2026-12-21 by the owner: "Approve the change"

This spec amends C.2 to C.5 and C.9 of `docs/specs/2026-12-19-agstd-step1.md` where they give the messages below; everything else there stands. It comes from `docs/plans/2026-12-21-adopter-messages.md` (answered by the owner on 2026-12-21: "Accept all").

## Outcome

`agstd --help` shows every command. `agstd check` warns when a repository runs tests that its `test_paths` do not match, and tells a file that is not tracked from one that is missing.

## Behaviour

**1. Help.** `agstd --help`, `agstd -h`, `agstd help`, and `agstd <command> --help` or `-h` with nothing after it, where `<command>` is `init`, `check`, `hook`, `verify`, `loosening`, `changelog`, `docs` or `upgrade`, print this text on stdout and exit 0. They work outside a Git repository, read no pin or config, write nothing and run no check.

```text
agstd keeps a repository's checks, records and commit headers to its rules.

Usage: agstd <command>

  init [--no-activate]           write the missing starter files and turn the hooks on
  check [--staged]               check the built-in rules
  hook pre-commit                run check --staged and every static check
  hook commit-msg <file>         check a commit header
  verify <base | --root>         run every check on HEAD and print the result
    --out <file>                   write the result to a file
    --candidate-kind <kind>        branch_head, landed_commit, integration_candidate
                                   or root_commit
    --pr-title <title>             check a pull request title too
    --prompt-rev <topic>@<rev>     record a prompt used; repeatable
  verify --check-result <file> <base | --root>
                                 check a saved result against HEAD
  verify --check-result <file> --offline
                                 check a saved result on its own
  loosening <base | --root> [--json]
                                 list changes that could weaken enforcement
  changelog [YYYY-MM] [--trunk <ref>] [--write]
                                 generate a month's changelog
  docs [<topic> | --list]        print a procedure, or list them
  upgrade [--sync-rules]         move the pin and rules file to this version
  --version                      print the version

Exit codes: 0 passed, 1 failed, 2 incomplete or error, 130 interrupted.
Start with: agstd docs rules
```

**2. Argument errors.** The five messages `invalid command or arguments` and `invalid verify`, `loosening`, `changelog` and `docs arguments` end with `; run agstd --help`. Exit codes stay 2. An unknown command outside a Git repository still says `not a Git repository`.

**3. `test_paths` that match nothing.** `check`, `check --staged` and `hook pre-commit` print one line when the config declares at least one check of kind `suite`, `test_paths` is not empty, and no tracked path in the content being checked matches any of its patterns:

`warn: paths.test_paths matches no tracked file; agstd loosening will not list test changes`

It comes after the `exception:` and `disabled:` lines and before every other `warn:` line. It is not counted as a failure.

**4. Files that are not tracked.** `check`, `check --staged`, `hook pre-commit` and `hook commit-msg` read the index. When a file they need is absent from the index but is on disk at that path as a regular file or a symlink, the message changes from missing to not tracked:

| Today | When the file is on disk |
|---|---|
| `agstd: error: <path> is missing` | `agstd: error: <path> is not tracked; run git add :/<path>` |
| `fail: <path>: missing` | `fail: <path>: not tracked; run git add :/<path>` |
| `warn: .githooks/pre-merge-commit: missing; agstd init writes it` | `warn: .githooks/pre-merge-commit: not tracked; run git add :/.githooks/pre-merge-commit` |

Exit codes, order and the failure count do not change.

## Failure cases

- The file is absent from disk too, or a directory is at its path: today's message.
- The name on disk differs in case, such as `agents.md` for `AGENTS.md`: today's message on every filesystem, including one that ignores case.
- `loosening`, `changelog` and `verify` read a commit, and `upgrade` reads the disk: their messages for a missing file do not change.
- `test_paths = []`, or no `suite` check: no warning from item 3.

## Scope

- `src/main.rs`, a new file for the help text, `src/check.rs`, `src/git.rs`, `src/config.rs`, and the argument messages in `src/verify.rs`, `src/loosening.rs`, `src/changelog.rs` and `src/docs.rs`.
- `README.md`, and the row in `src/docs/setup-demo.md` that quotes `fail: GLOSSARY.md: missing`.
- `BACKLOG.md`: the three items this settles.
- `tests/`: new fixtures, and the existing ones whose file is on disk but not tracked.
- Not touched: `docs/agstd.md` and its generated text, the starter files, the `verify` result, the version.

## Out of scope

Help per command, a reference for the `[[checks]]` and `[[setup]]` fields, and warnings for other path settings.

## Acceptance criteria

1. Every form in item 1 prints the exact text and exits 0, inside and outside a Git repository, and leaves the repository unchanged.
2. Each message in item 2 has the new ending and exits 2.
3. With a `suite` check, tests under `Tests/` and the default `test_paths`, `check` prints the warning, then `check: ok`, and exits 0. `check --staged` and `hook pre-commit` print it too.
4. No warning with `test_paths = ["Tests/**"]`, with `test_paths = []`, or with no `suite` check.
5. After `agstd init` with nothing staged, `check` exits 2 with the not-tracked message for `.agstd-version`, and so does `hook commit-msg`.
6. A record on disk but not tracked gives the not-tracked `fail:` line and exit 1; one absent from both gives `missing`.
7. The merge hook on disk but not tracked gives the not-tracked `warn:` line and exit 0.
8. With only `agents.md` present, the line for `AGENTS.md` is still `missing`, on macOS and Linux.

Map rows: none.
