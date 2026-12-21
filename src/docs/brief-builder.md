Use this to write the brief for the builder: the agent or person other than you who implements an approved spec. Run it in the lane (`agstd docs lane`) before the build starts. If you implement the spec yourself, in either lane mode, skip this topic.

## Inputs

- The approved spec: its path, and `git rev-parse HEAD:<spec path>` on the branch.
- The branch, and the base sha: `git merge-base <trunk> HEAD`, where `<trunk>` is the `trunk` value in `agstd.toml`.
- The allowed scope: the paths in the spec's Scope section, plus `BACKLOG.md` for `## Deferred` items only. In parallel mode, the test paths (`paths.test_paths` in `agstd.toml`) belong to the test writer.
- The commands: the `cmd` of each `[[checks]]` entry in `agstd.toml`, with its `dir`. If a command the build needs is not declared, stop and ask the owner.
- The change description: the pull request body. Where the repo has no pull requests, write it to `../<repo>-evidence/<branch>/description.md` and give the owner that path and its text in the conversation. `<repo>` is the repository directory's name; `<branch>` is the current branch.
- Before first using a directory beside the repo, run `mkdir -p` on it. If it already holds files from other work (anything not written for this branch), stop and ask the owner.
- To ask the owner, ask in the conversation or the pull request, and record the answer with its date in the change description.

## Steps

1. Run `mkdir -p ../<repo>-evidence/<branch>` and write the brief to `../<repo>-evidence/<branch>/brief-builder.md`, with these parts in this order:
   - Goal: one sentence, plus the spec path and blob id. The spec is the contract; the brief neither restates nor changes it.
   - Where to work: the branch in the repo's main checkout (its path), and the base sha. You make no edits there until the builder returns.
   - Allowed scope: the exact paths the builder may create or change, and `BACKLOG.md` for `## Deferred` items only. Everything else is read-only.
   - Exclusions: the test paths (in parallel mode), `agstd.toml`, `.agstd-version`, `docs/agstd.md`, `.githooks/`, and the spec.
   - Shared pieces: interfaces, types and fixtures that both writers depend on. If the spec does not say who owns one, the builder owns production code and interfaces, and the test writer owns everything under the test paths, fixtures included.
   - Commands: each command exactly as declared, with its `dir`.
   - Rules: `docs/agstd.md` applies. Commit headers are `<type>[(scope)][!]: <description>`. Every commit passes the full test command. Commit through the real hooks with plain `git commit`, never `--no-verify`; the repo is set up with `agstd init`, which activates them. Anything set aside goes under `## Deferred` in `BACKLOG.md` in this change.
   - Return: the last commit sha (`git rev-parse HEAD`), the changed paths, each command run with its exit code, each deviation from the spec with the reason, open questions, and the prompt revision used.
2. Decide whether the builder sees the new tests. Either is allowed. In parallel mode the tests reach the branch only after the builder is done, so by default you do not send them. Send them only if the builder asks, or a shared piece needs them, and say so in the brief.
3. Record the prompt revision `brief-builder@<version>`, from the first line of `agstd docs brief-builder`. If a skill adapted the brief, add `+skill:<name>@<rev>` with `<name>` and `<rev>` as the skill states them, or `@unknown`. It goes in the lane's `prompts_used`.
4. Send the brief file's text as the builder's first message, or as the prompt for a builder agent.
5. When the builder returns, check that `git rev-parse HEAD` in the main checkout equals the sha they returned. Find the branch's first commit (the approved spec and the plan's deletion) with `git log --reverse --format=%H <base sha>..<returned sha> | head -1`, run `git diff --name-only <that commit>..<returned sha>`, and confirm that every path is inside the allowed scope. The first commit itself is not the builder's work.
6. Rerun every command the builder reports yourself, and compare exit codes. Do not take the builder's results on trust.
7. Send each path outside scope, each mismatched result and each failed command back to the builder. A deviation that changes the spec goes to the owner.
8. Hand the returned sha to the lane (`agstd docs lane`, step 10), which applies the test patch on it.

## Done when

- `../<repo>-evidence/<branch>/brief-builder.md` names the spec and blob id, where to work, the scope, the exclusions, each shared piece's owner, the commands and the commit rule.
- The builder's return lists the last sha, changed paths, command results and deviations.
- Every changed path is within scope, your reruns match the builder's results, and the prompt revision is recorded.
