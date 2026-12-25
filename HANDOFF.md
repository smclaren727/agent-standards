# Handoff: where agstd stops

Written 2026-12-24. Remove this file with `git rm` in the first change that picks the work up.

## Goal

Decide what belongs in agstd, then act on the backlog items that follow from that decision. The owner's aim is to cut the documents a repo collects.

## State

- Branch `main`. The backlog commit is `355bde2`; this note is the commit after it.
- Done: a review of agent-owner and agent-ui-native after their v0.2.0 upgrades, and eight items in `BACKLOG.md` above `## Deferred`. Four come from the review. Four are potential changes the owner raised.
- Nothing is built. There is no plan and no spec, and `ROADMAP.md` is unchanged.
- The change description, the verify result and the loosening output are in `../agent-standards-evidence/backlog-adopter-review/`.

## Where the talk stopped

The owner asked whether their questions had a common theme. The answer given: agstd has no stated test for what belongs in it, so each case was being settled on its own. The owner has not replied to that answer. It named four undefined parts:

1. **Shipped or checked.** agstd prints 13 procedures. `verify` checks the lane record and nothing about a brief. The owner had read everything agstd prints as enforced.
2. **How long proof lasts.** Standing documents stay, and plans retire. Specs and lane records stay for good, and nothing says what they are for after the merge.
3. **The record of history.** The owner named the changelog. agstd generates it from commit headers only when asked, and none of the three repos has one.
4. **Who agstd is for.** If it is only the owner's repos, the procedures repeat the owner's own instructions. If it is any adopter, they carry the "how" for people without those instructions.

A candidate test was offered: agstd holds what a command checks, plus the text that defines what is checked. It keeps `lane`. It removes `brief-builder` and `hardening`. It also questions `planning`, `design` and `traps`, which the owner has not raised.

## The owner's positions, 2026-12-24

None is a decided change. Each is a backlog item.

- **Documents.** "I viewed those 4 + ARCHITECTURE as the standard documentation. Then the planning and spec riding along with changes and then retiring with the commit that landed them." The four are BACKLOG, ROADMAP, CHANGELOG and GLOSSARY. "The evidence files were a surprise to me. One of the things we are trying to address with this is doc bloat."
- **Hardening.** "I'm not sure if hardening should be a part agstd at all." It "could just end up being a separate skill that covers blindspots we might have here."
- **Briefs.** The owner's CLAUDE.md and AGENTS.md decide which providers and models do the work, "where agstd just states that the work needs to happen in a specific way, not who does the work."

## Next

1. Sort the 13 procedures by whether a command checks them. This was offered and not answered. It needs only reading: `src/docs.rs` lists the procedures, and `src/check*`, `src/verify*` and `src/loosening.rs` show what is checked.
2. Take the open questions below to the owner.
3. For each change the owner picks, follow `agstd docs planning`. It starts from a `ROADMAP.md` item the owner chose. A change to what `agstd docs` lists, to `agstd-lane-evidence/v1` or to the generated rules waits for a release that raises the minor version (`AGENTS.md`).

## Open questions for the owner

- What is the test for what belongs in agstd? Is the candidate above right?
- Is agstd for the owner's repos only, or for any adopter?
- What must a lane record or a spec still answer after its change has merged?
- Should the changelog be generated as a matter of course, so that specs and lane records can retire?
- Does `brief-tester` stay as it is? The recommendation given was yes: it describes the separation between test writer and builder that the lane record claims.
- When are specs and lane records removed, and who removes them?
- Should `verify` stop when it finds lane evidence missing, before it runs the checks?
- Should agstd ship a comparison for move-only changes?
- Where does a change description live for good in a repo with no pull requests, and when may the rest of a working folder be deleted? This backlog item was raised by the agent, not the owner; the owner may strike it.

## Findings left out of the backlog

- **Comments rule.** The generated rules do not define "doc comments". In agent-ui-native a test writer's attempt was remade only to remove `// MARK:` lines, which `agstd docs comment-pass` keeps. `agstd docs brief-tester` does not mention the rule.
- **A stale item in agent-ui-native.** Its `BACKLOG.md` has a deferred comments item that is out of date, and its `agstd check` prints `warn: comments: no check enforces this module`.
- **Loosening.** The two adopters have 18 saved passing verify results with 114 loosening items. 69 have effect `unknown`, and 46 of those are modified test files. `src/loosening.rs` gives every modified test file that effect.
- **The existing Deferred items.** No adopter hit any of the five.

## Read first

- `BACKLOG.md`, the eight items above `## Deferred`.
- `src/docs/lane.md`, `src/docs/brief-builder.md`, `src/docs/brief-tester.md`, `src/docs/hardening.md`, `src/docs/records.md`.
- `src/verify/lane.rs`: what `verify` reads from a lane record, and that it reads one only for a spec the range adds.
- `docs/agstd.md`, the `workflow_lane` block: the rule the lane procedures serve.
- `~/.claude/CLAUDE.md` and `~/.agents/AGENTS.md`: the owner's own rules for who does the work.
