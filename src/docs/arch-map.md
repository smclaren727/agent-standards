Use this to write or update `ARCHITECTURE.md`, the map of a repo's subsystems, under the `arch_map` module. Run it when a repo grows a second subsystem, and in any change that adds, removes or moves a subsystem, or changes what one owns, exposes or depends on.

## Inputs

- The checkout, and `[modules]` in `agstd.toml` (`arch_map` is on unless it is switched off with a table).
- The approved spec for the change, if there is one.
- `agstd` on `PATH` at the version in `.agstd-version` (`agstd --version` must print it). If it is missing or differs, stop and ask the owner.
- The change description: the pull request body. Where the repo has no pull requests, write it to `../<repo>-evidence/<branch>/description.md` and give the owner that path and its text in the conversation. `<repo>` is the repository directory's name; `<branch>` is the current branch.
- Before first using a directory beside the repo, run `mkdir -p` on it. If it already holds files from other work (anything not written for this branch), stop and ask the owner.
- To ask the owner, ask in the conversation or the pull request, and record the answer with its date in the change description.

## Steps

1. Start from one candidate subsystem per top-level module of the source tree: a crate, a package, or a directory directly under `src/` (or the language's equivalent). Tests, docs and config are not subsystems.
2. Find the entry points: binaries and `main` functions, CLI commands, HTTP routes, scheduled jobs, exported library roots.
3. Trace imports from each entry point. Note every import that crosses from one candidate to another, and what it imports.
4. Find who writes each piece of state (files on disk, database tables, caches, global or shared memory) and who enforces each rule (a validation, an invariant, a limit). Merge two candidates when both write the same state. Split one only when its parts write disjoint state and are imported separately.
5. If one subsystem remains, no map is needed yet. Ask the owner whether to switch `arch_map` off; that takes a `[modules.arch_map]` table with `enabled = false`, `reason`, `source` and `date` (`agstd docs rules`, steps 4 and 5). Write "one subsystem: <name>" and the owner's answer in the change description, and stop. If the owner says yes, the switch-off is its own change: follow `agstd docs rules` steps 4, 5 and 7 for it; this topic writes no map.
6. Write `ARCHITECTURE.md` at the repo root as one Markdown table with exactly these six columns, one row per subsystem, every cell filled:

   | Subsystem | Path | Responsibility | Owns | Public interface | Allowed dependencies |
   |---|---|---|---|---|---|

   - Subsystem: a short name.
   - Path: repo-rooted directories, files or globs.
   - Responsibility: one sentence on what it does.
   - Owns: the state it alone writes and the rules it alone enforces, from step 4. Write `nothing` only if step 4 found nothing.
   - Public interface: what other subsystems import from it (step 3), plus the entry points it exposes. On a first map this is what the code uses today.
   - Allowed dependencies: the subsystems it imports from today, by name, or `none`.
7. Check coverage: every tracked source file (`git ls-files`) falls under exactly one row's Path. Source is code the build compiles or the project runs, scripts included. Exempt: `paths.test_paths`, Markdown and text, `docs/`, config and data (`*.toml`, `*.json`, `*.yaml`, `*.yml`, `*.lock`, dotfiles). When unsure, count it as source.
8. On a later change, check the code against the map. Every cross-subsystem import must target a listed public interface, from a subsystem named in the caller's Allowed dependencies. If the approved spec names the map change, update the row. Otherwise fix the code, or ask the owner to approve the map change.
9. With `workflow_lane` on, the spec names each row it touches, and its approval covers them. Without the lane, ask the owner. Update the touched rows in the same change as the code.
10. Keep the file at or below 200 lines, or `[limits] max_arch_lines` if lower. Raising it takes a higher `max_arch_lines` plus a `limits.max_arch_lines` exception scoped `ARCHITECTURE.md` (`agstd docs rules`, steps 4 to 6).
11. Run `git add ARCHITECTURE.md` (and any code you changed), then `agstd check --staged`. A longer map fails with `ARCHITECTURE.md: <n> lines, limit <limit>`.

## Done when

- One subsystem: the change description says so with the owner's answer on switching `arch_map` off, and no map was written. Otherwise:
- Every subsystem has one row with all six columns filled, `Owns` included, and every tracked source file is under exactly one row.
- Every cross-subsystem import matches the map, or each mismatch is listed in the change description with the fix or the approval.
- Touched rows are updated in the same change as the code, and `agstd check --staged` exits 0 with them staged.
