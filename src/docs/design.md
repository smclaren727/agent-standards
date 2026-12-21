Use this before splitting a file or function: when a change would take a file past the line cap (check with `wc -l <file>`), or when a function is over the targets in step 6. The cap is 800 lines, or `[limits] max_file_lines` in `agstd.toml` if lower. It keeps one unit from being cut in two while both halves still share its state.

## Inputs

- The file or function to change.
- The test command: the `cmd` of each `kind = "suite"` check in `agstd.toml`, run from its `dir`. If none is declared, stop and ask the owner.
- `ARCHITECTURE.md`, if the `arch_map` module is on.
- The change description: the pull request body. Where the repo has no pull requests, write it to `../<repo>-evidence/<branch>/description.md` and give the owner that path and its text in the conversation. `<repo>` is the repository directory's name; `<branch>` is the current branch.
- Before first using a directory beside the repo, run `mkdir -p` on it. If it already holds files from other work (anything not written for this branch), stop and ask the owner.
- To ask the owner, ask in the conversation or the pull request, and record the answer with its date in the change description.

## Steps

0. Before any edit, run every `[[checks]]` `cmd` from its `dir` and save each command, exit code and output to `../<repo>-evidence/<branch>/baseline-design.txt`. If one fails, stop and ask the owner.
1. Map the state in the change description under "Design: state map": every variable, field, file, table and cache the unit reads and writes, and which functions write each. Write down the invariants that tie pieces of state together, such as "count equals the length of items".
2. Group the code by the state it writes. A cohesive operation reads its inputs, changes state that it alone owns, and returns a result.
3. Split only along those groups. Each new file or function owns its own state, takes explicit inputs and returns explicit results. Note in the state map which unit writes each piece.
4. Do not make a shared-state split. Its signs are: both halves change the same struct or global; a helper takes a mutable reference to the whole context; parameters are threaded through only to be passed on; or one invariant is kept across two files.
5. If no clean seam exists, keep the unit whole. If it must stay above the line cap, ask the owner to raise it for that path rather than cutting it: a higher `[limits] max_file_lines` plus a `limits.max_file_lines` exception scoped to the path (`agstd docs rules`, steps 4 to 6).
6. Aim for two advisory targets in each function: nesting depth at most 3, and cognitive complexity at most 15. `agstd check` does not enforce them. Use the language's linter if the repo has one. Otherwise count by hand. The body is level 0; each enclosing `if`, `switch`, `match`, loop, `catch`, ternary or closure adds one, and the depth is the deepest level. The score is:
   - +1 for each `if`, `else if`, `else`, `switch` or `match`, loop, `catch`, ternary, sequence of `&&` or `||`, jump to a label, and recursive call.
   - plus the level each `if`, `switch`, `match`, loop, `catch` or ternary sits at.
7. To get under a target: return early instead of nesting, extract a named operation with explicit inputs and results, and replace flag parameters with separate functions. Stop when the code reads more clearly; do not split further only to hit a number.
8. Where a function stays above a target, say why in the change description (for example, a parser whose cases mirror a grammar).
9. Rerun every check: each exits 0, and each suite's passed, failed and skipped counts match the step 0 baseline. If a subsystem's path, ownership or interface moved, update `ARCHITECTURE.md` (`agstd docs arch-map`). Run `git add` on the paths you changed, then `agstd check --staged`.

## Done when

- The state map lists each piece of state with exactly one unit that writes it.
- Each function you touched is within nesting 3 and complexity 15, or the change description explains the excess.
- Every check matches the baseline, and `agstd check --staged` exits 0.
