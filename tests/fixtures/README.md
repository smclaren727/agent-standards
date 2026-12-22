# agstd fixture pack

Cases for the nine step 1 commands, made from real Git commits by scripts. No object id is typed by hand: setups record ids and expected text refers to them by name.

## Layout

- `starter/tree/`: the starter files `agstd init` writes.
- `rules/`: the generated `docs/agstd.md` for each module combination, plus raised and lowered limits.
- `tools/lib.sh`: helpers every setup sources.
- `hook-pre-commit/` and `verify/`: the cases for `agstd hook pre-commit` and `agstd verify` (C.12 to C.14). They run offline with only `sh`, `git` and `python3`.
- `network/`: optional real-ecosystem versions (npm) of the four leak probes. Each case sets `needs_large_install = true`; a runner without npm skips the group. `validate.py` skips the setups of this group unless `AGSTD_FX_NETWORK=1` is set.
- `tools/validate.py`: runs every setup twice and checks the pack is well formed and deterministic. It needs no `agstd` binary.
- `tools/mkresult.py`: builds a saved `agstd-verify-result/v1` file from real Git ids, with `result_digest` computed per RFC 8785 (sorted keys, no whitespace, integers only), so a setup can save a result without the binary.
- `tools/lane.sh` and `tools/mkevidence.py`: build one real sequential test-first evidence file in a toy repo (spec, a `sh` test runner, attempt 1 `setup_error`, attempt 2 `assertion_failure`, the implementation, a later test change), with the patches made by `fx_patch` using C.14’s pinned Git options and hashes by `shasum -a 256`; `mkevidence.py` can tamper one field to give each L5 inconsistency.
- `tools/docsrange.sh` and `tools/summary.py`: the toy repo of the documentation-only cases (a silent static check and a suite that leaves a marker outside the slot), and a script that runs `agstd verify` and prints the exit, status, claim, each check and stderr.
- `tools/blind.py <out-dir>`: exports every case and table row without its expected result, under shuffled numbers, for readers who must answer from the spec alone. Give them `pack` and `cases`; `KEY.toml` maps numbers back.
- `<group>/<case>/case.toml` and `<group>/<case>/setup.sh`: one case each.
- `commit-msg/table.toml`: the shared message table, run against one setup.

## Running a case

1. Make an empty temp directory `R`, with empty `R/repo` and `R/tmp`. Create an empty `R/home/.gitconfig` and the empty directories `<cache>/agstd/slots` and `<cache>/agstd/facts` before setup.
2. Export:
   - `TMPDIR=R/tmp`, `HOME=R/home`, `GIT_CONFIG_GLOBAL=R/home/.gitconfig`, `GIT_CONFIG_NOSYSTEM=1`
   - unset `XDG_CACHE_HOME`. Under C.12 S6, `<cache>` is `R/home/Library/Caches` on macOS and `R/home/.cache` elsewhere.
   - `TZ=UTC`, `LC_ALL=C`
   - `FIXTURE_ROOT=R`, `FIXTURE_IDS=R/ids`, `FIXTURE_CASE=<case dir>`, `FIXTURE_PACK=<this dir>`
   - `GIT_AUTHOR_NAME`, `GIT_AUTHOR_EMAIL`, `GIT_COMMITTER_NAME` and `GIT_COMMITTER_EMAIL` as in `tools/lib.sh`
3. Run `bash setup.sh` with the working directory `R/repo`. Setups source `$FIXTURE_PACK/tools/lib.sh`.
4. Snapshot (see below), then run the command: `program` (default `agstd`, found on `PATH`) with `args`, in `R/<cwd>` (default `repo`). Keep the environment above plus `env`, with the date variables removed. `{{name}}` placeholders are expanded in `args` and `env` values too.
5. Compare the exit code, stdout, stderr and changes.

## Helpers

`tools/lib.sh` is sourced first by every `setup.sh`, with the working directory `$FIXTURE_ROOT/repo`. It sets `set -euo pipefail`, the four author and committer variables, `TZ=UTC`, `LC_ALL=C` and `GIT_CONFIG_NOSYSTEM=1`. Its helpers:

- `fx_init [dir]`: `git init` on branch `main` in `dir` (default `.`), with commit and tag signing off, and `core.autocrlf` and `maintenance.auto` false. A commit can start Git's background maintenance, and one failed setup (Git 2.54.0 on macOS) is consistent with a repack losing a commit made beside it. A clone does not inherit the setting, so a script that commits in a loop in a clone sets it there too.
- `fx_init_sha256 [dir]`: the same, in a SHA-256 repository.
- `fx_starter`: copy `starter/tree/` into the working directory.
- `fx_starter_commit`: `fx_init`, `fx_starter`, stage everything and commit it as `root` on 2026-12-01 with the message `chore: adopt agstd`.
- `fx_record <name> <rev>`: record `rev`'s full id as `name`.
- `fx_value <name> <text>`: record a plain value; expected text reads it as `{{name}}`.
- `fx_commit <name|-> <date> <message> [git commit args]`: commit what is staged (empty allowed, hooks off, message verbatim) with author and committer date `date`, and record `HEAD` as `name` unless it is `-`.
- `fx_merge <name|-> <date> <message> <branch>...`: a `--no-ff` merge of the branches (hooks off, message verbatim) with that date, recorded the same way.
- `fx_change <text>`: append the line to `src/work.txt` and stage it, so a commit has a tree change.
- `fx_lines <n> <path> [no-final-lf]`: write `n` lines `line <i>` to `path`, creating its directories; `no-final-lf` drops the last line feed.
- `fx_bytes <n> <path>`: write exactly `n` bytes of `a`, no line feed, creating directories.
- `fx_pad <path> <total bytes>`: append `a` bytes, no line feed, until the file has exactly that size.
- `fx_config <toml text>`: replace `agstd.toml` with the text, byte for byte.
- `fx_off <module> <date>`: print, on stdout, the `[modules.<module>]` table that switches a default-on module off on `date`.
- `fx_rules <file in rules/>`: install that generated rules file as `docs/agstd.md`.
- `fx_hooks_on`: set `core.hooksPath` to `.githooks`, as `agstd init` does.
- `fx_host`: record `this_host`, `other_host` (a concrete host this machine does not meet), `this_family` and `other_family` (`linux` or `macos`), and set the shell variables `THIS_HOST`, `OTHER_HOST`, `THIS_FAMILY` and `OTHER_FAMILY` to the same values. It fails on a system or architecture other than Linux or macOS on arm64 or x86_64.
- `fx_cfgdigest <name> [rev]`: record `sha256:<hex>` of `agstd.toml`'s bytes at `rev` (default `HEAD`).
- `fx_sum <file>`: print the SHA-256 hex of a file.
- `fx_script <path>`: write stdin to `path`, creating its directories.
- `fx_mkresult <mkresult.py args>`: save a result for `HEAD` to `$FIXTURE_ROOT/result.json` with `tools/mkresult.py`, without the `agstd` binary.

`tools/lane.sh` is sourced after `lib.sh` by the lane setups. Its helpers:

- `fx_lane <mutation> [variant]`: build a toy repo whose branch `feature` goes from `base0` through a spec, then tests and implementation after a real sequential test-first run, then `docs/evidence/2026-12-10-greet.json` built by `mkevidence.py` with `mutation` (`none`, or a name in its `MUTATIONS`). Facts for the evidence file go to `$FIXTURE_ROOT/ev`. `variant`:
  - `full` (default): every commit above.
  - `undeclared`: no evidence file.
  - `plan`: as `undeclared`, and the spec commit also deletes a plan of the same name.
  - `nospec`: no spec in the range; the branch changes `src/` only.
  - `speconly`: the range is the spec commit alone.
  - `laneoff`: `workflow_lane` switched off (with the `comments-arch_map.md` rules); a spec commit and a code commit, with no test-first run.

  In `nospec`, `speconly` and `laneoff`, `base0` already holds a passing `tests/ok.sh`.

  It records `root` and `base0` always; `spec` except for `nospec`; `feat` except for `speconly`; `ev` for `full` only; `specblob`, `a1sha`, `a2sha` and `finalsha` for `full`, `undeclared` and `plan`; and `head`, `tree` and `cfgdig` (through `fx_finish_lane`) always.
- `fx_finish_lane`: record `HEAD` as `head`, its tree as `tree`, and `agstd.toml`'s digest at `HEAD` as `cfgdig`.

## `case.toml`

| Key | Meaning |
|---|---|
| `description` | What the case shows, with the spec item it tests. |
| `setup` | Setup script; default `setup.sh` in the case directory, or `@pack/<path>`. |
| `program` | `agstd` (default), `git`, or `sh`. `sh` runs a script for a case that needs several steps (two hook runs with an edit between, a clone and a loop); the setup copies the script from the case directory (`cp "$FIXTURE_CASE/run.sh" ../run.sh`) and `args = ["../run.sh"]`. The script's exit code is its last command's, and `agstd` on `PATH` is the binary under test. |
| `args` | Argument list. |
| `cwd` | Directory under `R` to run in; default `repo`. |
| `env` | Extra environment. |
| `exit` | Expected exit code. |
| `stdout` / `stderr` | Exact expected bytes. An omitted key means empty. |
| `stdout_prefix` / `stderr_prefix` | Expected leading bytes, used instead of the exact form. |
| `stdout_json` | stdout parsed as JSON must equal this JSON. |
| `stdout_json_ignore` | JSON pointers (RFC 6901, with `*` standing for any array index) removed from both sides before the `stdout_json` comparison, e.g. `["/checks/*/duration_ms", "/result_digest"]`. Used for fields a fixture cannot fix (durations, the concrete host, the Git version, the build id in `agstd_build`) or that the spec leaves free (error wording). |
| `result_json` / `result_json_ignore` | The same two comparisons for a file written by `--out`: tables keyed by the file's path relative to `R/repo`. |
| `check_result_digest` | `true`: the runner recomputes `result_digest` (SHA-256 of the RFC 8785 form of the result without that key, `sha256:<hex>`) of stdout's JSON, and of every `result_json` file, and requires it to match the stored one. |
| `needs_network` / `needs_large_install` | `true` for a case that cannot run offline or needs a real ecosystem. Such cases live in `network/` and say so in `description`; no other case may set them. |
| `changes` | The exact set of paths that change, relative to `R/repo` (a `../` prefix reaches siblings). Tokens: `:git-config` (the repository's config file), `:index`, `:refs` (any ref or `HEAD`), `:objects` (the set of Git object names). A path that changes kind between file, link and directory is listed itself, never implied by the paths that were under it. |
| `[files]` | Exact content after the run, as `path = "<source>"`. The source is a file relative to the case directory, or `@pack/<path>` relative to this directory, or `@absent`. |
| `[modes]` | Expected mode after the run, as `path = "755"` or `"644"`. |

In expected text, `{{name}}` is the full id recorded as `name`, and `{{name:7}}` its first seven hex digits. A setup can also record a plain value (`fx_value name text`, one line, no line feed): `fx_host` records `this_host` (the concrete host, such as `macos-arm64`), `other_host` (a concrete host this machine does not meet), `this_family` and `other_family` (`linux` or `macos`), and `fx_cfgdigest name` records `sha256:<hex>` of `agstd.toml`'s bytes.

Durations never appear in an exact `stdout` or `stderr` (`validate.py` rejects `ms` figures there): a timeout's text carries the configured limit, and anything else is matched with a `_prefix` form or the ignore list. A command whose output interleaves agstd's stdout with a child's, as `git commit` does when Git copies a hook's stdout to stderr, uses `stderr_prefix` and silent checks.

## Snapshot

Snapshot all of `R/tmp` and `R/home` except `R/home/.gitconfig` and these direct entries in `<cache>/agstd/slots` with a 16-digit lowercase hexadecimal key: directories `<key>/` and `<key>.stamps/` and regular files `<key>.lock`. Also exclude regular files `<cache>/agstd/facts/<key>` with the same key format. Skip the cached directory contents entirely. Leftovers such as `slots/.tmp*` count as changes.

For the rest of `R`, include every file except `R/ids` and the contents of `.git` directories, keyed by path, holding bytes, mode, and link target for symlinks, plus every directory (kind only). Plus the repository config file, the index file's bytes and `HEAD` of `R/repo` and of the work tree containing `R/<cwd>` when that is another one (both map to `:index` and `:refs`), and `git for-each-ref`. For each distinct Git common directory of those work trees, compare the names of loose objects and `pack/*.pack` and `pack/*.idx` files under `objects/`, without reading their bytes. Declare `:objects` once if any set changes. A path that is added, removed, edited or changes mode counts as changed. A created or removed directory is implied by any changed path under it; one with no changed path under it is listed itself.

## Determinism

Setups use fixed dates through `fx_commit`, fixed names, no signing and no global config. `tools/validate.py` runs each setup twice and compares the recorded ids and trees.

## `commit-msg/table.toml`

One setup (`commit-msg/setup.sh`) and many rows. For each row, write `message` byte for byte to `R/msg`. Then run `agstd hook commit-msg ../msg` in `R/repo` and expect `hook_exit` and `hook_stderr` (empty when absent), with stdout empty and nothing changed. `verify_exit` and `changelog` record the same message's outcome for `verify` and the changelog section, for the stored-message readers, as if Git stored the message verbatim (`--cleanup=verbatim`). The changelog column is exercised by the `changelog/` cases; the `verify_exit` column by `verify/*-commit-message-table-verify-column`, which commits every row's message as a single-commit range in a clone and prints `<name> <exit>` per row.
