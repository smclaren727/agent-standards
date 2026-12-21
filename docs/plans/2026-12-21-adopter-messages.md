# Plan: messages that help someone adopting agstd

Created: 2026-12-21

## Source

Not a `ROADMAP.md` item. The owner chose three `BACKLOG.md` items on 2026-12-21 ("Build them"): "No help text", "The default `test_paths` matches nothing in a `Tests/` repo" and "`check` calls an untracked file missing".

## Outcome

1. `agstd --help` shows every command and exits 0.
2. A repository that runs tests but whose `test_paths` match no tracked file gets a warning.
3. A required file that is on disk but not tracked is reported as not tracked, with the command that fixes it.

## Constraints

- No version bump, and no change to the generated `docs/agstd.md`, `agstd.toml`, the `verify` result or any exit code except help's.
- A new line is a `warn:`, never a `fail:`, so no adopted repository starts failing.
- A new repository with no tests yet gets no new warning.

## Options

**Help.** (a) One text for the whole program, printed by `agstd --help`, `-h`, `help` and `agstd <command> --help`. (b) A text per command. Recommended: a. There are eight commands with few flags; one screen holds them all.

**`test_paths`.** (a) Warn whenever a pattern matches nothing. Every new repository would see it, because the default is `tests/**` and it has no tests yet. (b) Warn only when a declared pattern differs in case from a tracked folder. It misses `spec/` and `__tests__/`. (c) Warn when the repository declares a `suite` check and no `test_paths` pattern matches a tracked file. Recommended: c. It speaks only when tests are known to exist, and catches any folder name. A repository that keeps its tests inside source files sets `test_paths` to match them, or to `[]` to silence the warning.

**Untracked files.** (a) Say "not tracked" when the file is on disk and absent from the index. (b) Also read untracked files as if they were staged. Recommended: a. Commits and `verify` never see an untracked file, so `check` must not pass because of one.

## Dependencies

None.

## Out of scope

- Help inside `agstd docs` topics, and a reference for the `[[checks]]` and `[[setup]]` fields (its own backlog item).
- Warnings for `golden_paths`, `tool_configs`, `size_exempt` or `cache_dirs`.
- `verify`, `loosening` and `changelog`, which read a commit, not the index.

## Acceptance examples

- `agstd --help`, outside a Git repository: the usage text on stdout, exit 0. It names every command, every `verify` flag and `agstd docs --list`.
- `agstd verify --help`: the same text, exit 0, and no check runs.
- `agstd bogus`: exit 2, and the error ends `; run agstd --help`.
- A repository with a `suite` check, tests under `Tests/`, and the default `test_paths`: `agstd check` prints `warn: paths.test_paths matches no tracked file; agstd loosening will not list test changes`, and still ends `check: ok` with exit 0.
- The same repository with `test_paths = ["Tests/**"]`, or `[]`: no warning.
- A new repository after `agstd init` with no suite check: no warning.
- After `agstd init` with nothing staged, `agstd check`: `agstd: error: .agstd-version is not tracked; run git add .agstd-version`, exit 2.
- `GLOSSARY.md` on disk but not tracked: `fail: GLOSSARY.md: not tracked; run git add GLOSSARY.md`, exit 1.
- `GLOSSARY.md` deleted from disk and the index: `fail: GLOSSARY.md: missing`, as today.

## Open questions

1. Accept the recommended option for each of the three? Recommended: yes.

   Answer, 2026-12-21, the owner: "Accept all".
