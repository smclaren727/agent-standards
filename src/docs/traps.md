Use this when a check passes and you are not sure it ran, or before you trust results in a repo for the first time. Each trap has where to look, a test, and a fix. On first trust, run all four in order. When one check is in doubt, run the traps whose "Where" covers that check's `cmd`.

## Inputs

- The `[[checks]]` entries in `agstd.toml` and the scripts and Make targets their `cmd` runs.
- The change description: the pull request body. Where the repo has no pull requests, write it to `../<repo>-evidence/<branch>/description.md` and give the owner that path and its text in the conversation. `<repo>` is the repository directory's name; `<branch>` is the current branch.
- Before first using a directory beside the repo, run `mkdir -p` on it. If it already holds files from other work (anything not written for this branch), stop and ask the owner.
- Tests run in a throwaway worktree, never in your checkout: `mkdir -p ../<repo>-trap`, then `git worktree add --detach ../<repo>-trap HEAD`. Remove it after the last test with `git worktree remove --force ../<repo>-trap`. Fixes are made in your checkout.

## A shell pipeline hides a failure

- Where: every `cmd` of the `[[checks]]` in `agstd.toml`, and every script those commands run. Search them for `|`.
- Sign: a command such as `cargo test | tee test.log` exits 0 although the tests failed, because a pipeline's exit status is that of its last stage.
- Test: in the throwaway worktree, make the first stage fail: for a test command, change one expected value in an existing assertion; for any other command, give it an argument it rejects. Run the pipeline, then `echo $?`. A 0 means the failure is masked.
- Fix: in Bash or Zsh, put `set -o pipefail` first, or check `${PIPESTATUS[0]}` (Bash). In plain `sh`, which may lack `pipefail`, write to a file instead (`cargo test > test.log 2>&1`) and check that exit code. A check in `agstd.toml` runs with no shell, so if it needs a pipeline, name the shell and option in `cmd`: `["bash", "-o", "pipefail", "-c", "cargo test | tee test.log"]`.

## A Make target collides with a file

- Where: every Make target named in a `[[checks]]` `cmd`, and the targets they depend on.
- Sign: `make test` prints `make: 'test' is up to date.` and exits 0 without running anything, because a file or directory named `test` exists. An action target is one that does not build a file of its own name, such as `test`, `lint`, `fmt`, `check` or `clean`.
- Test: in the throwaway worktree, for each action target `<t>`: if a file or directory `<t>` already exists, run `make -n <t>` as it is; otherwise `touch <t>`, run `make -n <t>`, then delete `<t>`. If it printed no commands, the target is shadowed.
- Fix: declare every action target phony, `.PHONY: test lint fmt check clean`, and rerun the test; the commands must print.

## A suppression is scoped too wide

- Where: the tool configs. `agstd loosening --root` compares `HEAD` with the empty tree, so it lists every tracked file in its categories; the tool configs are its `[config_change]` lines, such as `- [config_change] added pyproject.toml (effect=unknown): tool config`.
- Rule: a tool suppression is never written in a comment (`# noqa`, `eslint-disable`, `# type: ignore`). Fix the code first. If the code cannot change, configure the tool. Attributes such as Rust's `#[allow(...)]` are code, so the comments rule allows them, but the same order applies: fix the code first, and keep the attribute, on the smallest item, only when that fails. A suppression cannot be an exception in `agstd.toml`.
- Sign: config that turns a rule off for the whole repo, or turns off every rule for a path, to silence one finding.
- Fix: scope it to the one rule and the exact paths. For example, Ruff `[tool.ruff.lint.per-file-ignores]` with `"scripts/legacy.py" = ["F401"]`, or an ESLint config entry with `files: ["src/legacy/**"]` and only that rule set to `"off"`.
- Test: in the throwaway worktree, add a second violation of the same rule in a file outside that scope, run the `[[checks]]` `cmd` that runs the tool, and confirm it reports the violation. Name the config change and its reason in the change description.

## A Python editable install leaks into another checkout

- Where: only repos with a `.venv` and a `pyproject.toml`. Skip this trap otherwise.
- Sign: tests pass in a worktree or second clone, but import another checkout's code. `pip install -e .` writes a `.pth` file (often `__editable__*.pth`) into `.venv` that points at the path it was installed from, so a copied or shared `.venv` keeps that path.
- Test: in your checkout, `<package>` is the import name: `[project] name` in `pyproject.toml`, with `-` replaced by `_`. Run `.venv/bin/python -c "import <package>; print(<package>.__file__)"`; it must print a path inside the current checkout. Also run `cat .venv/lib/python*/site-packages/*.pth` and check every path it names.
- Fix: never copy or link a `.venv` between checkouts. Rebuild it inside the checkout under test (`python -m venv --clear .venv`, then reinstall), rerun the test, and only then trust test results.

## Done when

For each trap you ran, the change description names what you found and fixed, and:

- Every pipeline found under "Where" fails when any stage fails.
- Every action target in a check is `.PHONY` and still runs with a same-named file present.
- Every suppression is fixed in code, or lives in tool config (or a code attribute) scoped to one rule and the smallest scope, and is named in the change description.
- In a Python repo, the import test prints a path inside this checkout.
- The throwaway worktree is removed.
