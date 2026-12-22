# agstd

`agstd` is a small command-line tool that holds a repository to a set of standards when most of its commits are written by LLM agents. It is one static Rust binary. It works with any language, host or agent, because the project declares its own checks and `agstd` only runs and records them.

Version 0.2.0. It runs on macOS and Linux and needs Git. It is used on its own repository and on two others.

Run `agstd --help` to list all commands and options.

## What it does

- **Checks the exact content being committed.** A check sees the staged or committed files and nothing else, never the working checkout. An unstaged edit cannot make a commit pass or fail.
- **Runs the project's own checks.** `agstd.toml` lists them. Fast `static` checks run in the pre-commit hook; every check runs in `agstd verify` before merge. A range that changes only Markdown no check reads skips the `full` checks, and the result says so.
- **Records a verification result.** `verify` writes a JSON result bound to one commit, the config and the host, with a digest, so a later reader can confirm what was verified.
- **Lists changes that loosen the rules.** `agstd loosening` shows changes to tests, tool configs, hooks and policy files in a range, with the lines each gained and lost, for a reviewer to judge.
- **Carries the procedures an agent needs.** `agstd docs <topic>` prints the written procedure or prompt for a task, such as planning, writing a spec, or briefing a builder and a test writer.

It has no sandbox. Every check runs with the user's own permissions and is reported as `unconfined`.

## Install

```sh
cargo install --locked --path .
```

There is no published binary, so build it from a checkout of this repository. `agstd --version` names the version and the commit the binary was built from:

```text
agstd v0.2.0 (9cb35a6e1f02)
```

The build reads `<commit>-modified` when tracked files had changes, and `unknown` outside a Git work tree. Only the version is compared with a repository's pin.

## Start in a repository

```sh
agstd init --no-activate
```

This writes ten files and leaves the hooks off so the files can be read first:

| File | Purpose |
|---|---|
| `.agstd-version` | The pinned `agstd` version |
| `agstd.toml` | The project's checks, setups and exceptions |
| `docs/agstd.md` | The generated rules; not edited by hand |
| `AGENTS.md` | The project's own instructions, linking to the rules |
| `ROADMAP.md`, `BACKLOG.md`, `GLOSSARY.md` | The three root records |
| `.githooks/pre-commit`, `.githooks/commit-msg`, `.githooks/pre-merge-commit` | The hooks; `pre-merge-commit` runs the same checks as `pre-commit` when `git merge` makes a commit |

A file that already exists is kept as it is and never rewritten, so `init` adopts a repository that has its own `AGENTS.md`, `BACKLOG.md` or hooks. It prints `wrote` or `kept` for each file, then a `todo:` line for each kept file that `agstd check` will refuse, with `check`'s own words:

```text
wrote .agstd-version
wrote agstd.toml
kept AGENTS.md
...
todo: AGENTS.md: no Markdown link to docs/agstd.md
next: stage these files, do each todo, then run agstd check --staged
```

A path that is a directory or a symlink, or a hook that is not executable, is refused with exit 2 before anything is written. In a repository set up before the merge hook existed, `agstd check` fails because `.githooks/pre-merge-commit` is missing; run `agstd init` again to add it.

Run `agstd init` without the flag to turn the hooks on. Then declare the project's checks:

```toml
trunk = "main"

[[checks]]
name = "lint"
group = "static"
kind = "check"
cmd = ["cargo", "clippy", "--locked", "--", "-D", "warnings"]

[[checks]]
name = "tests"
group = "full"
kind = "suite"
cmd = ["python3", "tools/run-tests.py"]
```

A check that needs installed dependencies declares a `[[setup]]` entry, because untracked and ignored folders such as `node_modules` are not part of the content a check sees. `agstd docs setup-demo` explains this.

Two settings tell `agstd` what it cannot see for itself:

- `enforces = ["comments"]` on a check says that the check rejects comments. While the `comments` module is on and no check is marked, `agstd check` warns.
- `paths.test_reads` lists Markdown that a check reads outside `paths.test_paths`, such as a test input or a file compiled into the build.

A range is documentation-only when every changed path ends in `.md` and none is under `paths.test_paths`, `paths.golden_paths` or `paths.test_reads`. `agstd verify` then skips the `full` checks and records `coverage_claim` `docs_only`. A Markdown file that a check reads and no list names can change without that check running.

## Commands

| Command | What it does |
|---|---|
| `agstd init [--no-activate]` | Writes the missing starter files, keeps the rest, and turns the hooks on |
| `agstd check [--staged]` | Checks the built-in rules: file sizes, records, the rules file, the config |
| `agstd hook pre-commit` | Runs `check --staged` and every `static` check on the staged content |
| `agstd hook commit-msg <file>` | Checks the commit header: `<type>[(scope)][!]: <description>` |
| `agstd verify <base \| --root>` | Runs every check on a commit and writes the verification result; a documentation-only range skips the `full` checks |
| `agstd loosening <base \| --root>` | Lists changes in the range that could weaken enforcement, with line counts |
| `agstd changelog [YYYY-MM] [--write]` | Generates a month's changelog from commit headers |
| `agstd docs [<topic> \| --list]` | Prints a procedure or prompt |
| `agstd upgrade [--sync-rules]` | Moves the pin and the rules file to this binary's version |
| `agstd --version` | Prints the version and the build |

Exit codes are the same everywhere: `0` passed, `1` failed, `2` incomplete or an error that stopped the run, `130` interrupted. Incomplete means `agstd` could not give an answer; it is never treated as a pass.

## Where things are

- [`docs/specs/2026-12-19-agstd-step1.md`](docs/specs/2026-12-19-agstd-step1.md): the spec. Its build contract is normative.
- [`tests/fixtures/`](tests/fixtures/README.md): the fixture pack, the executable form of the spec. Each case builds a real Git repository and states the exact exit code and output.
- [`docs/agstd.md`](docs/agstd.md): the rules this repository itself follows.
- [`ROADMAP.md`](ROADMAP.md): planned work, and a list of what has not been verified.
- [`BACKLOG.md`](BACKLOG.md): known gaps set aside.

## Develop

```sh
cargo test --locked
cargo clippy --all-targets --locked -- -D warnings
python3 -I tests/fixtures/tools/validate.py
```

The test suite needs `sh`, `git` and `python3`. Commits go through the repository's own hooks, so `agstd` must be installed and on `PATH`.

## License

Licensed under either of the [Apache License, Version 2.0](LICENSE-APACHE) or the [MIT license](LICENSE-MIT), at your option.
