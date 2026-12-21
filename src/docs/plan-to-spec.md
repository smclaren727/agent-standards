Use this to turn an agreed plan into the approved spec that builders and test writers work from. Run it when every blocking question in a `docs/plans/` file has the owner's answer.

## Inputs

- The plan, `docs/plans/YYYY-MM-DD-topic.md`, on the trunk, with its questions answered.
- `ARCHITECTURE.md`, when the `arch_map` module is on.
- The trunk: the `trunk` value in `agstd.toml`.
- `agstd` on `PATH` at the version in `.agstd-version` (`agstd --version` must print it). If it is missing or differs, stop and ask the owner.
- To ask the owner, ask in the conversation or the pull request, and record the answer with its date in the spec.

## Steps

1. Create the branch from the trunk: `git switch -c <topic> <trunk>`, named after the plan's topic (for example `pin-repair`), unless `AGENTS.md` sets a branch naming convention.
2. Write `docs/specs/YYYY-MM-DD-topic.md`, using today's date (`date +%F`) and the plan's topic. Under its `#` title, put `Status: Proposed` and `Created: YYYY-MM-DD`, then these sections:
   - Outcome: the user-visible result, from the plan's Outcome.
   - Behaviour: each observable result, with exact outputs, exit codes and files written, so that a test can assert it. Each acceptance example in the plan becomes at least one.
   - Failure cases: for each input in the Behaviour section, what happens when it is missing, malformed or contradicts another, and for each Constraint, what happens when it is broken.
   - Scope: the files and directories the build may change, found by tracing where the Behaviour lives in the code (and in `ARCHITECTURE.md` rows when the map exists); and what it must not touch.
   - Out of scope: carried from the plan.
   - Acceptance criteria: numbered, each testable on its own.
   - Map rows, when `arch_map` is on: each `ARCHITECTURE.md` row the change touches, by Subsystem name and column, with the new text; or `Map rows: none`.
3. Check the spec against the plan. Every acceptance example is covered by a criterion, and nothing contradicts an answer the owner gave.
4. Show the owner the spec in the conversation: its path and its full text. Ask for approval. On an explicit yes, change the status line to `Status: Approved` and add a line `Approved: YYYY-MM-DD by the owner: "<their words>"`.
5. Stage the spec with `git add docs/specs/YYYY-MM-DD-topic.md`, and delete the plan with `git rm docs/plans/YYYY-MM-DD-topic.md`. `git diff --cached --name-only` must list those two paths and nothing else.
6. Run `agstd check --staged`, then make the first commit on the branch through the real hooks (plain `git commit`, never `--no-verify`): the approved spec and the plan's deletion, and nothing else, as `docs(spec): <topic>`.
7. Anything else found while writing the spec, such as `BACKLOG.md` items, goes in a later commit on the branch, never in the first.
8. Any later change to the spec needs the owner's approval again, recorded the same way, in its own `docs(spec):` commit.

## Stop and ask

- The plan leaves a blocking question unanswered.
- The change needs an architecture change the owner has not approved.

## Done when

- The spec says `Status: Approved` with the `Approved:` line, and is in the first commit on the branch together with the plan's deletion, and nothing else (`git show --name-status <first commit>` lists exactly those two).
- With `arch_map` on, the spec names every touched map row, or says none.
- `agstd check --staged` exits 0. The next step is `agstd docs lane`.
