Use this to write the brief for the test writer, who derives tests from the approved spec without ever seeing the implementation. Run it in the lane (`agstd docs lane`) when a separate test writer works in parallel with the builder.

## Inputs, all from the lane

- The branch, and its first commit, which holds the approved spec and the plan's deletion and nothing else.
- The spec path, and `spec_sha` (lane step 2: `git rev-parse HEAD:<spec path>`).
- `original_base_sha` (lane step 2): the commit the branch started from.
- `../<repo>-base`: the worktree at `original_base_sha` made in lane step 3. `<repo>` is the repository directory's name.
- The test paths (`paths.test_paths` in `agstd.toml`), the repo's test layout and fixture format, and the test command: the `cmd` of each `kind = "suite"` check in `agstd.toml`, with its `dir`. If none is declared, stop and ask the owner.
- Before first using a directory beside the repo, run `mkdir -p` on it. If it already holds files from other work (anything not written for this branch), stop and ask the owner.

## Steps

1. Make a checkout with no implementation in it. Find the branch's first commit with `git log --reverse --format=%H <original_base_sha>..<branch> | head -1`, run `mkdir -p ../<repo>-tests ../<repo>-tests-evidence ../<repo>-evidence/<branch>`, then `git worktree add --detach ../<repo>-tests <that commit>`. Never give the test writer the builder's branch name, worktree, shas or patches.
2. Write the brief to `../<repo>-evidence/<branch>/brief-tester.md`, with these parts, every placeholder filled with its real value:
   - Goal: one sentence, plus the spec path and blob id.
   - Where to work: `../<repo>-tests` for writing, `../<repo>-base` for failing runs, `../<repo>-tests-evidence/` for patches (the writer's own folder, so the brief carries no branch name). The base sha: `<original_base_sha>`.
   - The rule: do not read, run or ask about the implementation, the builder's branch or the builder's messages. Run no command that lists other refs or commits (`git log --all`, `git branch`, `git show` of any commit but the base). If you see any of it, stop and say so.
   - Allowed paths: only the test paths.
   - Conventions: test layout, naming, fixture format, the test command with its `dir`, and how to run a single test.
   - What to write: for each spec criterion, success, boundary and failure cases, each test naming the criterion it checks. Take expected values from the spec, never from running code. Drive behaviour through something that exists at the base (a CLI command, a public function), so the tests compile there.
   - The procedure, for attempt `N` = 1, 2, …: in `../<repo>-tests`, `git add -- <test paths>`, then `env -u GIT_EXTERNAL_DIFF -u GIT_DIFF_OPTS -u GIT_LITERAL_PATHSPECS -u GIT_GLOB_PATHSPECS -u GIT_NOGLOB_PATHSPECS -u GIT_ICASE_PATHSPECS LC_ALL=C GIT_ATTR_NOSYSTEM=1 git --attr-source="$(git hash-object -t tree --stdin </dev/null)" -c core.quotePath=true -c diff.suppressBlankEmpty=false -c core.bigFileThreshold=512m -c core.looseCompression=1 -c core.attributesFile=/dev/null -c diff.default.binary=auto -c 'diff.default.xfuncname=^[a-zA-Z_$].*' diff --binary --full-index --no-color --no-ext-diff --no-textconv --no-renames --no-relative --diff-algorithm=myers --indent-heuristic -U3 --inter-hunk-context=0 --src-prefix=a/ --dst-prefix=b/ -O/dev/null --submodule=short --ignore-submodules=none --cached <original_base_sha> -- ':(glob)<glob>'… > ../<repo>-tests-evidence/attempt-N.patch`, with one `':(glob)<glob>'` pathspec for each `paths.test_paths` glob (for example `':(glob)tests/**'`), so the patch holds exactly the files `agstd` counts as tests. Also record the failing ids: the selected ids that failed. Record `shasum -a 256` of it, its files, and the selected test ids (the tests it adds or changes). In `../<repo>-base`, `git apply ../<repo>-tests-evidence/attempt-N.patch`, run the test command narrowed to those ids with the runner's own filter, and record the exact command, exit code and output. Then `git reset --hard` and `git clean -fd` there. Classify the run. Never overwrite an earlier attempt; each new one says why it was needed.
   - The classes: only `assertion_failure` counts: every selected test ran, and at least one failed on an assertion (expected against actual) about spec behaviour. A compile error (`compile_error`), a crash or missing fixture before the assertion (`setup_error`), a `timeout`, or a run of zero tests (`empty_selection`) is inconclusive: correct the tests and make a new attempt.
   - Return: each attempt's patch path, hash, files, selected ids, command, exit code, output and class; a table mapping each test to its criterion; questions where the spec is ambiguous; and a statement that you saw no implementation.
3. Record the prompt revision `brief-tester@<version>`, from the first line of `agstd docs brief-tester`. If a skill adapted it, add `+skill:<name>@<rev>` as the skill states them, or `@unknown`. It goes in the lane's `prompts_used`.
4. Send the brief's text as the test writer's first message, or as a fresh agent's prompt. Keep every builder message and file out of that channel. Do not use `../<repo>-base` yourself while they work.
5. On return, check that each patch touches only test paths and every criterion has a test. Rerun the last attempt's failing run yourself: confirm `git status --porcelain` is empty in `../<repo>-base` (else `git reset --hard` and `git clean -fd` there), apply the patch, run the same command, and reset again. It must come out `assertion_failure`.
6. If the test writer saw the implementation, record it, discard their tests, and start again with a fresh writer.
7. Copy every patch with `cp ../<repo>-tests-evidence/attempt-*.patch ../<repo>-evidence/<branch>/` and check each hash still matches the return. Hand to the lane, for its steps 10 and 13: the last attempt's patch path `../<repo>-evidence/<branch>/attempt-<N>.patch` (the accepted patch), and every attempt's record from the return, with `author` set to `test_writer`. Remove the checkout with `git worktree remove ../<repo>-tests`, then `rm -r ../<repo>-tests-evidence`.

## Done when

- The test writer worked only in `../<repo>-tests`, `../<repo>-tests-evidence` and `../<repo>-base`, and states they saw no implementation; you sent them nothing but the brief and your replies to their questions.
- The return has every attempt, the criterion map, and a last attempt that your own rerun classifies `assertion_failure`.
- Spec ambiguities are listed for the owner, the prompt revision is recorded, and the patch path and records are handed to the lane.
