# agstd

`agstd` is a small command-line tool that holds a repository to a set of standards when most of its commits are written by LLM agents. It is one static Rust binary. It works with any language, host or agent, because the project declares its own checks and `agstd` only runs and records them.

Version 0.1.0. It runs on macOS and Linux and needs Git. It has been used only on its own repository so far.

## What it does

- **Checks the exact content being committed.** A check sees the staged or committed files and nothing else, never the working checkout. An unstaged edit cannot make a commit pass or fail.
- **Runs the project's own checks.** `agstd.toml` lists them. Fast `static` checks run in the pre-commit hook; every check runs in `agstd verify` before merge.
- **Records a verification result.** `verify` writes a JSON result bound to one commit, the config and the host, with a digest, so a later reader can confirm what was verified.
- **Lists changes that loosen the rules.** `agstd loosening` shows changes to tests, tool configs, hooks and policy files in a range, for a reviewer to judge.
- **Carries the procedures an agent needs.** `agstd docs <topic>` prints the written procedure or prompt for a task, such as planning, writing a spec, or briefing a builder and a test writer.

It has no sandbox. Every check runs with the user's own permissions and is reported as `unconfined`.

## Install

```sh
cargo install --locked --path .
```

There is no published release yet, so build it from a checkout of this repository.

## Start in a repository

```sh
agstd init --no-activate
```

This writes nine files and leaves the hooks off so the files can be read first:

| File | Purpose |
|---|---|
| `.agstd-version` | The pinned `agstd` version |
| `agstd.toml` | The project's checks, setups and exceptions |
| `docs/agstd.md` | The generated rules; not edited by hand |
| `AGENTS.md` | The project's own instructions, linking to the rules |
| `ROADMAP.md`, `BACKLOG.md`, `GLOSSARY.md` | The three root records |
| `.githooks/pre-commit`, `.githooks/commit-msg` | The hooks |

`init` works only when none of the nine files exist yet, or when all of them do. A repository that already has some of them, most often its own `AGENTS.md` or `BACKLOG.md`, is refused with exit 2 and nothing is written:

```text
agstd: error: 2 of 9 agstd files present; missing: .agstd-version, agstd.toml, ...
```

Until `init` can adopt such a repository, do it by hand: run `agstd init --no-activate` in an empty scratch repository, copy the missing files across, and leave the existing ones in place. Then run `agstd check`, which says what the existing files still need: `AGENTS.md` must link to `docs/agstd.md`, and `BACKLOG.md` needs a `## Deferred` heading.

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

## Commands

| Command | What it does |
|---|---|
| `agstd init [--no-activate]` | Writes the nine files and turns the hooks on |
| `agstd check [--staged]` | Checks the built-in rules: file sizes, records, the rules file, the config |
| `agstd hook pre-commit` | Runs `check --staged` and every `static` check on the staged content |
| `agstd hook commit-msg <file>` | Checks the commit header: `<type>[(scope)][!]: <description>` |
| `agstd verify <base \| --root>` | Runs every check on a commit and writes the verification result |
| `agstd loosening <base \| --root>` | Lists changes in the range that could weaken enforcement |
| `agstd changelog [YYYY-MM] [--write]` | Generates a month's changelog from commit headers |
| `agstd docs [<topic> \| --list]` | Prints a procedure or prompt |
| `agstd upgrade [--sync-rules]` | Moves the pin and the rules file to this binary's version |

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
