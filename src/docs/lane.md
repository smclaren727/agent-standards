Use this to build an approved spec so that the tests come from the spec, not from the code, and the evidence shows it. Run it on a branch whose first commit holds the approved spec and the plan's deletion, with the `workflow_lane` module on. For a gap test from a hardening run, `agstd docs hardening` step 12 names the changes to this procedure.

## Inputs

- Git 2.41 or later. Attempts and the final patch use the repository’s empty tree for attributes and run under `LC_ALL=C`. Local `.git/info/attributes` still takes precedence and can change patch bytes.

- The branch, and its first commit: the approved spec at `docs/specs/YYYY-MM-DD-topic.md` and the plan's deletion, nothing else.
- The base: `git merge-base <trunk> HEAD`, where `<trunk>` is the `trunk` value in `agstd.toml`.
- The test command: the `cmd` of each `kind = "suite"` check in `agstd.toml`, run from its `dir`. If none is declared, stop and ask the owner.
- The test paths: `paths.test_paths` in `agstd.toml`.
- `agstd` on `PATH` at the version in `.agstd-version` (`agstd --version` must print it). If it is missing or differs, stop and ask the owner.
- `<repo>` is the repository directory's name. Worktrees and evidence go beside it: `../<repo>-base`, `../<repo>-evidence/<branch>/`.
- Before first using a directory beside the repo, run `mkdir -p` on it. If it already holds files from other work (anything not written for this branch), stop and ask the owner.
- The change description: the pull request body. Where the repo has no pull requests, write it to `../<repo>-evidence/<branch>/description.md` and give the owner that path and its text in the conversation. `<repo>` is the repository directory's name; `<branch>` is the current branch. Creating the pull request is out of scope here.
- To ask the owner, ask in the conversation or the pull request, and record the answer with its date in the change description.

## Steps

1. Record the prompt revisions in `prompts_used`: `lane@<version>` from the first line of `agstd docs lane`, and the same for each brief you hand out (`brief-tester@<version>`, `brief-builder@<version>`). If a skill adapted one, append `+skill:<name>@<rev>` with `<name>` and `<rev>` as the skill states them, or `@unknown` if it states no version.
2. Record `spec_path`, `spec_sha` (`git rev-parse HEAD:<spec_path>`) and `original_base_sha` (`git rev-parse <base>`). Run `mkdir -p ../<repo>-base ../<repo>-evidence/<branch>`.
3. Run the baseline: `git worktree add --detach ../<repo>-base <original_base_sha>`, then run the test command there. Record the command, exit code and the passed, failed and skipped counts. If it does not pass, stop and ask.
4. Choose the mode, and record it:
   - **Parallel**: you can start a second agent or person who has not seen, and will not see, the implementation (for example a fresh subagent given only the brief). That writer writes the tests; a builder, or you, implements.
   - **Sequential test-first**: otherwise. You write the tests first, then implement. When unsure, choose sequential.
5. Write the tests from the spec alone, in the test paths, each test naming the spec criterion it checks. In parallel mode the test writer does this from `agstd docs brief-tester` (hand it `spec_path`, `spec_sha`, `original_base_sha` and `../<repo>-base`), and a builder other than you works from `agstd docs brief-builder` at the same time. Drive the behaviour through something that exists at the base, such as a CLI command or a public function. A test that cannot compile against the base gives an inconclusive run.
6. Make attempt 1's patch, outside the tracked tree. Stage the tests with `git add -- <test paths>` so new files are included. Then run `env -u GIT_EXTERNAL_DIFF -u GIT_DIFF_OPTS -u GIT_LITERAL_PATHSPECS -u GIT_GLOB_PATHSPECS -u GIT_NOGLOB_PATHSPECS -u GIT_ICASE_PATHSPECS LC_ALL=C GIT_ATTR_NOSYSTEM=1 git --attr-source="$(git hash-object -t tree --stdin </dev/null)" -c core.quotePath=true -c diff.suppressBlankEmpty=false -c core.bigFileThreshold=512m -c core.looseCompression=1 -c core.attributesFile=/dev/null -c diff.default.binary=auto -c 'diff.default.xfuncname=^[a-zA-Z_$].*' diff --binary --full-index --no-color --no-ext-diff --no-textconv --no-renames --no-relative --diff-algorithm=myers --indent-heuristic -U3 --inter-hunk-context=0 --src-prefix=a/ --dst-prefix=b/ -O/dev/null --submodule=short --ignore-submodules=none --cached <original_base_sha> -- ':(glob)<glob>'… > ../<repo>-evidence/<branch>/attempt-1.patch`, with one `':(glob)<glob>'` pathspec for each `paths.test_paths` glob (for example `':(glob)tests/**'`), so the patch matches the files `agstd` counts as tests. Record its SHA-256 (`shasum -a 256 <patch>`), its files, and the selected test ids: every test defined in a file the patch adds, and every test whose body the patch changes in an existing file, written as the runner's filter takes them. When unsure whether a test changed, include it.
7. Run the failing run. In `../<repo>-base`, run `git apply <patch>`, then run the test command narrowed to the selected ids with the runner's own filter (for example `cargo test <name>` or `pytest <file>::<test>`). Record the exact command, exit code and output. Reset that worktree with `git reset --hard` and `git clean -fd` inside it, never in your branch checkout.
8. Classify the run:
   - `assertion_failure`: the runner reports every selected test as run, and at least one failed on an assertion (expected against actual) about behaviour the spec requires. This is the only class that counts.
   - Inconclusive: `compile_error`, `setup_error` (a missing fixture, a crash before the assertion), `timeout`, or `empty_selection` (nothing ran). Fix the tests and repeat steps 6 to 8 as attempt 2, 3 …, saving each patch under its own number.
9. Keep every attempt. A correction never overwrites an earlier one; each new attempt records why it was needed.
10. Implement the spec. Keep the tests staged and uncommitted until the full test command passes with them and the implementation together; then commit through the real hooks with plain `git commit`, never `--no-verify`. No commit on the branch is red. In parallel mode, take from the test writer the last attempt's patch path and every attempt's record, and from the builder the sha they returned; check `git rev-parse HEAD` equals that sha, then run `git apply --index <last attempt patch>`. Run the test command. Commit only when it passes. If a test fails, check it against the spec and send the fault back to the writer it belongs to.
11. Compare the final tests with the last attempt. Run `env -u GIT_EXTERNAL_DIFF -u GIT_DIFF_OPTS -u GIT_LITERAL_PATHSPECS -u GIT_GLOB_PATHSPECS -u GIT_NOGLOB_PATHSPECS -u GIT_ICASE_PATHSPECS LC_ALL=C GIT_ATTR_NOSYSTEM=1 git --attr-source="$(git hash-object -t tree --stdin </dev/null)" -c core.quotePath=true -c diff.suppressBlankEmpty=false -c core.bigFileThreshold=512m -c core.looseCompression=1 -c core.attributesFile=/dev/null -c diff.default.binary=auto -c 'diff.default.xfuncname=^[a-zA-Z_$].*' diff --binary --full-index --no-color --no-ext-diff --no-textconv --no-renames --no-relative --diff-algorithm=myers --indent-heuristic -U3 --inter-hunk-context=0 --src-prefix=a/ --dst-prefix=b/ -O/dev/null --submodule=short --ignore-submodules=none <original_base_sha> HEAD -- ':(glob)<glob>'… > ../<repo>-evidence/<branch>/final.patch`, with the same `':(glob)<glob>'` pathspec for each `paths.test_paths` glob, record `shasum -a 256 ../<repo>-evidence/<branch>/final.patch`, and run `diff <last attempt patch> ../<repo>-evidence/<branch>/final.patch`. No output means no change. Otherwise list each changed test file with the reason, so any weakening is visible.
12. Record `current_base_sha`: `git rev-parse <base>` now. It equals `original_base_sha` unless the branch was rebased.
13. Write the evidence as the file `docs/evidence/<spec stem>.json`, where `<spec stem>` is the spec's file name without `.md`, so it sits beside the spec it builds, and commit it on the branch through the real hooks. It is the one lane record that lives in the repo, so a fresh clone and CI can check it. `schema` is `agstd-lane-evidence/v1`, and `mode` is `sequential_test_first` or `parallel` (this declares the lane). Each attempt carries its whole patch as the string `test_patch`, with `test_patch_sha256` its SHA-256, and `failing_ids`: the selected ids that failed, written as in `selected_ids`. `author` is `self` for an attempt you made and `test_writer` for one a separate writer made. `correction_reason` is `null` for attempt 1, otherwise one sentence: the previous attempt's class and what changed. `failure_summary` names the failing test and its expected and actual values. The raw patches stay in `../<repo>-evidence/<branch>/`.

    ```json
    {
      "schema": "agstd-lane-evidence/v1",
      "mode": "sequential_test_first or parallel",
      "spec_path": "", "spec_sha": "",
      "original_base_sha": "", "current_base_sha": "",
      "baseline_run": {"command": "", "exit_code": 0, "passed": 0, "failed": 0, "skipped": 0},
      "attempts": [{"attempt": 1, "author": "self or test_writer", "correction_reason": null,
        "test_patch": "<the patch text>", "test_patch_sha256": "", "test_patch_files": [],
        "selected_ids": [], "failing_ids": [],
        "command": "", "exit_code": 1,
        "failure_classification": "assertion_failure, compile_error, setup_error, timeout or empty_selection",
        "failure_summary": "<test id>: expected <x>, got <y>"}],
      "candidate_comparison": {"final_patch_sha256": "", "matches_last_attempt": true,
        "post_failure_test_changes": [{"path": "", "reason": ""}]},
      "prompts_used": ["lane@v0.2.0"]
    }
    ```

14. Check every commit. In `../<repo>-base`, for each sha in `git rev-list --reverse <original_base_sha>..HEAD` (run in your checkout), run `git checkout --detach <sha>` and the full test command. Put each sha with its exit code in the change description under "Commit runs". A nonzero exit means the branch must be rewritten before handover; ask the owner how. Then run `git worktree remove ../<repo>-base`.
15. Run `agstd verify <base>` on the final commit and put its result in the change description. Add `--prompt-rev <topic>@<version>` for each prompt you used. It checks the committed evidence file and runs every check in `agstd.toml`. A prompt revision's version must be the pin, or the pin at `<base>` when the branch changes it. If it does not pass, fix the cause; never report the change as verified.

## Who records what in parallel mode

- The test writer: steps 5 to 9. That is the tests, each attempt's patch, hash, files, selected ids and failing ids, the failing run, its class, and every attempt kept. They return all of it with the patch files.
- The builder: the implementation, inside its allowed scope, its last sha and its command results.
- You, running the lane: steps 1 to 4 and 10 to 15. Before accepting the last attempt, rerun its failing run yourself (steps 7 and 8). Then apply the tests and write the evidence.

## Stop and ask

- The baseline fails.
- The spec is ambiguous enough that two tests could both be right.
- A test must be weakened or deleted after its failing run.

## Done when

- The change description has the prompts used, the mode, the baseline, every attempt with its class (the last one `assertion_failure`, in either mode), the comparison, the commit runs, and the `agstd verify <base>` result.
- Every sha under "Commit runs" exited 0, and attempt 1 is still in the evidence.
