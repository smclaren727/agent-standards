Use this to turn one item of the owner's direction into a written plan that a spec can be drawn from. Run it when the owner picks a `ROADMAP.md` item to work on next.

## Inputs

- The `ROADMAP.md` item the owner chose, quoted exactly.
- The repo, its `ARCHITECTURE.md` if present, and any specs under `docs/specs/` that bear on the item.
- The trunk: the `trunk` value in `agstd.toml`.
- `agstd` on `PATH` at the version in `.agstd-version` (`agstd --version` must print it). If it is missing or differs, stop and ask the owner.
- To ask the owner, ask in the conversation or the pull request, and record the answer with its date in the plan.

## Steps

1. Confirm with the owner which `ROADMAP.md` item this plan serves. Do not plan from an item they have not picked.
2. Name the file `docs/plans/YYYY-MM-DD-topic.md`, using today's date (`date +%F`) and a topic of lowercase letters, digits and single hyphens (`2026-12-19-pin-repair.md`). With `workflow_lane` on, `agstd check` fails any other name directly in `docs/plans/`.
3. Write the plan with these sections:
   - Source: the roadmap item, quoted.
   - Outcome: what is true for a user when this is done.
   - Constraints: the rules, decisions and limits that bind it, with their paths.
   - Options: the approaches considered, with a recommendation and why.
   - Dependencies: other subsystems, repos or people it waits on.
   - Out of scope: what this plan will not do.
   - Acceptance examples: concrete inputs and expected results. Give at least one for each sentence of the Outcome, and at least one failure example.
   - Open questions: each one the owner must answer, with your recommended answer.
4. When you find something outside the plan's scope, or work another repo needs, do not widen the plan. Add a `- ` item to `BACKLOG.md` above the `## Deferred` heading, with what it is, why it matters, and the plan's path as its source. It goes in the same commit as the plan.
5. Commit the plan and any `BACKLOG.md` items on the trunk, as `docs: plan <topic>`, through the real hooks (plain `git commit`, never `--no-verify`). Commit directly on the trunk unless `AGENTS.md` or the owner says the trunk takes changes only through pull requests; when unsure, ask the owner. In that case use a branch `plan/<topic>`, open a pull request, and wait for the owner to merge it. Either way the plan must be on the trunk before `agstd docs plan-to-spec` branches from it.
6. Take the open questions to the owner. Record each answer in the plan with its date, and commit again the same way.
7. A question blocks the spec when its answer could change behaviour, scope or an acceptance example. When unsure, treat it as blocking.

## Stop and ask

- The roadmap item is unclear, or conflicts with an existing spec or decision.
- An option needs a rule exception, a module switched off, or a change to `ARCHITECTURE.md`.

## Done when

- `docs/plans/YYYY-MM-DD-topic.md` is on the trunk with every section filled.
- Every blocking question is answered in the plan with its date.
- Out-of-scope discoveries are in `BACKLOG.md`, and `agstd check --staged` exited 0 before each commit.
- The plan stays until it becomes a spec (`agstd docs plan-to-spec`) or is dropped. Either way it is then deleted with `git rm`.
