Use this to show that every rule the repo promises really refuses a bad change. Run it once when agstd is first set up in a repo, and again in any change that alters enforcement: the pin, `agstd.toml`, the hooks, a tool config, or a check command.

## Inputs

- A clean checkout: `git status --porcelain` prints nothing.
- `agstd` on `PATH` at the version in `.agstd-version` (`agstd --version` must print it). If it is missing or differs, stop and ask the owner.
- `docs/agstd.md` and the `[[checks]]` entries in `agstd.toml`.
- The change description: the pull request body. Where the repo has no pull requests, write it to `../<repo>-evidence/<branch>/description.md` and give the owner that path and its text in the conversation. `<repo>` is the repository directory's name; `<branch>` is the current branch.
- Before first using a directory beside the repo, run `mkdir -p` on it. If it already holds files from other work (anything not written for this branch), stop and ask the owner.

## Check and setup fields

`agstd` runs the checks one after another in a copy of the repo, not in your checkout. Before each check it resets the copy to the staged content (`agstd hook pre-commit`) or the commit (`agstd verify`), and keeps only the setup `outputs` and `cache_dirs`. Those folders are shared, not isolated: what one check changes in them, later checks and later runs can see. Your untracked, ignored and unstaged files are never in the copy, so a check that needs `node_modules` or another installed folder fails until it has a `[[setup]]`: see "Checks that need installed dependencies" below.

`[[checks]]`, one table per check:

| Field | Meaning | Default |
|---|---|---|
| `name` | unique name, used in every result | required |
| `group` | `"static"` runs in the hook and in `verify`; `"full"` runs only in `verify` | required |
| `kind` | `"check"`, `"suite"` (tests) or `"acceptance"` (a deployed or end-to-end workflow); `static` allows only `"check"` | required |
| `cmd` | the command as a list of arguments; no shell | required |
| `dir` | folder to run in, relative to the top level | `"."` |
| `host` | `any`, `linux`, `macos`, `linux-x86_64`, `linux-arm64`, `macos-arm64` or `macos-x86_64`; elsewhere the hook skips the check and `verify` marks it `pending` | `"any"` |
| `enforces` | use `["comments"]` for a check that rejects comments | `[]` |
| `timeout_secs` | whole seconds, at least 1 | 30 for `static`, 600 for `full` |
| `needs` | names of the setups to run first | `[]` |
| `workflow` | what an `acceptance` check exercises, in words; not allowed on other kinds | required for `acceptance` |
| `outside_inputs` | a list of strings naming what the check uses from outside the repo, such as `["staging API"]`; copied into the `verify` result, not checked | `[]` |

A `suite` check must also write a JSON report to the path in the environment variable `AGSTD_SUITE_REPORT`. `executed` is `passed` plus `failed`, and the top-level counts are the sum of the parts:

```json
{"schema": "agstd-json/v1", "completed": true, "selection": null, "empty_reason": null,
 "counts": {"executed": 8, "passed": 8, "failed": 0, "skipped": 1, "todo": 0, "cancelled": 0},
 "parts": [{"name": "unit", "completed": true,
  "counts": {"executed": 8, "passed": 8, "failed": 0, "skipped": 1, "todo": 0, "cancelled": 0}}]}
```

`[[setup]]`, one table per install step:

| Field | Meaning | Default |
|---|---|---|
| `name` | unique; lowercase letters, digits and `-` | required |
| `cmds` | a list of commands, each a list of arguments; no shell | required |
| `inputs` | globs for the tracked files the setup reads; a change to one runs it again | required |
| `outputs` | folders the setup creates, relative to the top level and not tracked; kept between runs | required |
| `tools` | names of programs on `PATH`; a changed program runs the setup again | `[]` |
| `env` | environment variables for the setup and for every check that needs it; `{slot}` stands for the top level of the copy | `{}` |
| `dir` | folder to run in, relative to the top level | `"."` |
| `timeout_secs` | whole seconds, at least 1 | 600 |

`cache_dirs` under `[paths]` lists untracked folders to keep between runs, such as a build cache.

## Checks that need installed dependencies

In `agstd.toml`, give the install a `[[setup]]` table. For example:

```toml
[[setup]]
name = "deps"
cmds = [["npm", "ci"]]
inputs = ["package.json", "package-lock.json", "prisma/schema.prisma", ".nvmrc"]
outputs = ["node_modules"]
```

Put `needs = ["deps"]` on each check that uses the install. List every file the setup reads in `inputs`. Include the Prisma schema beside the lockfile if the install generates a client. For a tool behind a version manager, include its pin file, such as `.nvmrc` or `rust-toolchain.toml`.
Keep incremental build caches in `paths.cache_dirs`. For Rust, set `cache_dirs = ["target"]` under `[paths]` so a static `cargo clippy` check can reuse the last build on each commit.

Each check or setup gets a fresh `AGSTD_RUN` token. When it ends, agstd kills the processes it started that are still running, even if they left the process group. On Linux agstd must become the child subreaper and see exactly its own PID on the `NStgid:` line in `/proc/self/status`. Before the first command it records its children. It skips the entire sweep if it cannot read or parse a process’s `/proc/<pid>/stat` unless the process vanished, or if any running descendant is not a direct child agstd started and still holds. This includes jobs inherited from a hook wrapper or left by a Git helper. When it skips, it prints `leftovers of check <name> not swept: <reason>`, or the same for a setup. The scan is not atomic and can miss a fork during the scan. A zombie leader still counts as running while another thread remains. While a check runs, unless the sweep is skipped, agstd reaps adopted children that have exited. After group cleanup agstd sends SIGKILL once per newly adopted running child and keeps checking for children to reap. On macOS one kqueue watches descendants across all commands. agstd stops recorded survivors, finds and stops their children, then kills them, checking unique ids before each stop or kill. Before sending SIGCONT to a stopped process it did not kill, agstd checks the unique id again. It skips SIGCONT only if it reads a different id. It also kills same-user processes that carry the token. Neither kills agstd, its parent or the process group of the command just ended. Still escaping: daemons started through launchd or systemd; on Linux, a descendant under another user; on macOS, a process whose parent forked it and exited before agstd listed that parent's children, when it also hides or clears its environment, as Apple system binaries like `/bin/sh`, `/bin/sleep` and `/usr/bin/perl` do. Such a process can keep a deleted `TMPDIR`. Disable the launcher in the setup's `env` table when needed. For example, set `RUSTC_WRAPPER = ""` to bypass sccache.

Add one demonstration row for setup reuse. Run `agstd hook pre-commit` with a static check that needs the setup, stage a valid change to a setup input and run the hook again. Quote `setup <name>: ran (identity changed)` from the second run. Undo the edit and rerun the hook.

## Steps

1. Make the list of promised rules: one row per bullet of `docs/agstd.md`, and one row per `[[checks]]` entry in `agstd.toml`. A bullet that names several limits (the size caps) gets one row per limit.
2. Give each row its real entry point, the break and the expected refusal. Use this table for the `docs/agstd.md` rows. A row it marks `unverified` has no entry point that can refuse. A bullet the table does not cover is `unverified` with the reason "no entry point". A row for a module that is off is `n/a: module off`.

   | Rule | Break (staged with `git add`) | Entry point and expected refusal |
   |---|---|---|
   | Comments, where a check is marked | add a plain comment to a source file | the marked check fails through the hook or `agstd verify` |
   | Documentation-only | change a Markdown file a test reads so the test fails, alone in a commit | `agstd verify <base>` fails on the test instead of skipping it |
   | Merge hook | `git rm .githooks/pre-merge-commit` | `agstd check`: `fail: .githooks/pre-merge-commit: missing; agstd init writes it` |
   | Pin | set `.agstd-version` to `v0.0.9` | `agstd check --staged`: exit 2, `.agstd-version pins v0.0.9 but this is agstd v0.2.0` |
   | Size, lines | add an 801-line text file | `agstd check --staged`: exit 1, `fail: <path>: 801 lines, limit 800` |
   | Size, `AGENTS.md` | pad `AGENTS.md` to 8,193 bytes | exit 1, `fail: AGENTS.md: 8193 bytes, limit 8192` |
   | Link to rules | replace the link in `AGENTS.md` with a bare path | exit 1, `fail: AGENTS.md: no Markdown link to docs/agstd.md` |
   | Exceptions | add a complete `[[exceptions]]` entry (`rule`, `scope`, `date`, `source`, `instead`) with `rule = "limits.none"` | exit 2, `agstd.toml: exception 'limits.none': unknown rule` |
   | Records | `git rm --cached GLOSSARY.md` (no `git add` after it) | exit 1, `fail: GLOSSARY.md: not tracked; run git add :/GLOSSARY.md` |
   | Deferred | delete the `## Deferred` line | exit 1, `fail: BACKLOG.md: no '## Deferred' heading` |
   | Rules file | change one word of `docs/agstd.md` | exit 1, `fail: docs/agstd.md: differs from the generated rules; run agstd upgrade --sync-rules` |
   | Map size (`arch_map` on) | make `ARCHITECTURE.md` 201 lines | exit 1, `fail: ARCHITECTURE.md: 201 lines, limit 200` |
   | Dated names (lane on) | add `docs/plans/notes.md` | exit 1, `fail: docs/plans/notes.md: not named YYYY-MM-DD-topic.md` |
   | Commit headers | write `update stuff` to a message file outside the repo | `agstd hook commit-msg <file>`, run from inside the repo: exit 1, `fail: commit header is not '<type>[(scope)][!]: <description>': update stuff` |
   | Verification | none | `agstd verify <base>` on the final commit; quote its result. It is the merge gate, not a refusal row |
   | Prompts, Inventory, Changelog, Setup demonstration, the `comments` module, spec-first commit, tests from the spec | none | `unverified`: these are judged in review, or the `comments` module has no mechanical rule |

   An exit-2 refusal is one stderr line that starts `agstd: error: `; an exit-1 refusal is a `fail:` line. For a `[[checks]]` row, the entry point is that check's `cmd`, run from its `dir`, and it must exit nonzero. The break is the smallest edit that the check exists to catch: for a `suite` check, change one expected value in an existing test assertion; for a formatter, mis-indent one line of a source file; for a linter, add an unused variable or import. If none of those fits, mark the row `unverified` with the reason "no break chosen".
3. Confirm the clean start: `agstd check --staged` exits 0 and prints `check: ok`.
4. Make one break, and only one, and stage it. Run its entry point. It must refuse with the expected exit code, and the message must name this rule and this path. A refusal for any other reason does not count: undo the break, fix it, and try again.
5. Copy the exact command and the refusal lines it printed.
6. Undo the break: `git restore --staged --worktree <path>` for a tracked file (for the Records row, `git restore --staged GLOSSARY.md`), or `git rm --cached <path>` and delete the file for a new one. Confirm `git status --porcelain` is empty, then rerun the entry point and confirm exit 0.
7. Repeat steps 4 to 6 for every row. Commit nothing from the demonstration.
8. A real `git commit` is the entry point for the commit rules. With a break staged, run `git commit -m "<header>"` (use `update stuff` for the header row). Git must exit 1 (it reports any refused hook that way), `HEAD` must not move (`git rev-parse HEAD` before and after), and stderr or stdout must show the rule's line. `agstd hook commit-msg <file>` and `agstd hook pre-commit` print the exact exit and lines, so quote those too. Add a row `real git commit` with the refusal. Then show the merge entry point, `.githooks/pre-merge-commit`: on a throwaway branch, commit one break that `agstd check --staged` refuses with `git commit --no-verify` (the only `--no-verify` commit in this procedure), switch back, and run `git merge --no-ff -m "Merge branch '<branch>'" -m "chore: demonstrate the merge hook" <branch>`. Git must exit 1, `HEAD` must not move, and the output must show the rule's line. Then run `git merge --abort` and delete the branch. Add a row `real git merge` with the refusal.
9. If a break was accepted (its entry point exited 0), undo it. List it under "Rules that did not hold", and keep its row in the table.
10. In the change description, add a section "Setup demonstration": one row per rule with the command, the quoted refusal, `unverified` or `n/a` with its reason, and `undone: yes`. Then add "Rules that did not hold" (or `none`) and "Gaps", listing every `unverified` row.

## Done when

- Every row shows a quoted refusal through its real entry point, or is marked `unverified` with a reason and listed under Gaps, or `n/a: module off`.
- Every accepted break is listed under "Rules that did not hold".
- `git status --porcelain` is empty and `agstd check --staged` exits 0 after the last undo.
