Use this to find decisions in recent specs that no test protects: break each one on purpose and see whether the suite notices. Run it only when the owner starts a hardening run over a range of history.

## Inputs

- The range from the owner: `<from>` (for example the commit of the last hardening run) and `<to>` (for example the trunk tip), both already present locally.
- The test command: the `cmd` of each `kind = "suite"` check in `agstd.toml`, run from its `dir`. If none is declared, stop and ask the owner.
- `<repo>` is the repository directory's name; the isolated checkout `../<repo>-harden` and the evidence directory `../<repo>-evidence/<branch>` go beside it. In this topic `<branch>` is `harden-<to>`, with `<to>` as a short sha (one folder per run, no slash).
- Before first using a directory beside the repo, run `mkdir -p` on it. If it already holds files from other work (anything not written for this branch), stop and ask the owner.
- The report goes in your reply to the owner, and in `../<repo>-evidence/<branch>/harden-<to>.md` (with `<to>` as a short sha). The run itself changes no repo files.

## Steps

1. Work from local Git only. Make zero host API calls: no `gh`, no REST or GraphQL requests, no pull request lookups. Use the refs already on this machine and do not fetch; if they may be stale, say so at the top of the report.
2. List the specs that changed: `git diff --name-only <from>..<to> -- docs/specs`. This list is the whole input; do not gather specs any other way.
3. For each listed spec, read both revisions with `git show <from>:<path>` and `git show <to>:<path>`. Skip the first read if the spec was added. If it was deleted, read only `<from>` and record its decisions as removed; they get no break. Write down every decision that is new or changed, one observable rule per line, with its line number at `<to>`.
4. Map each decision to the code that enforces it and the tests that check it: `git grep -n <pattern> <to> -- .`, with patterns from the decision's names, messages and values. Record a table: decision, spec path, code location, tests. A decision with no enforcing code is recorded as `no code found` and counts as a survivor.
5. Make an isolated checkout: `mkdir -p ../<repo>-harden ../<repo>-evidence/<branch>`, then `git worktree add --detach ../<repo>-harden <to>`. Run the test command there and save its command, exit code and counts in the report. If it does not pass, stop and ask.
6. Break one decision at a time in that checkout. Invert a condition, drop a branch, shift a boundary by one, skip a validation, or return a fixed value: the smallest edit that makes the decision false. Make one break per decision, plus one more for each numeric boundary (one on each side). The break must compile; if it does not, rewrite it. Number the breaks 1, 2, ….
7. Run the test command. Record the break as `killed` when a test fails because of it (name the test), or `survived` when the suite still passes. For a survivor, save the break with `git diff > ../<repo>-evidence/<branch>/harden-break-<n>.patch`.
8. Restore the checkout with `git reset --hard` and `git clean -fd` inside `../<repo>-harden`. Confirm `git status --porcelain` is empty before the next break.
9. Repeat steps 6 to 8 for every break.
10. For each survivor, write a gap-test brief to `../<repo>-evidence/<branch>/harden-gap-<n>.md`: the decision, the spec path and its line at `<to>`, the break patch path, and the behaviour a test must assert.
11. Remove the checkout: `git worktree remove ../<repo>-harden`.
12. Hand the gap tests to the lane. Each is built with `agstd docs lane` on a branch `harden/<topic>` cut from `<to>`, with these changes, because its spec is already approved on the trunk: the branch has no spec commit; `spec_path` is the brief's spec path and `spec_sha` is `git rev-parse <to>:<spec path>`; `original_base_sha` is `<to>`; and the failing run (lane steps 7 and 8) is made in `../<repo>-base` with `harden-break-<n>.patch` applied before the test patch, since the code at `<to>` already passes. The test must pass at `<to>` without the break. A `no code found` decision needs code, so it goes to the owner first, who decides whether it takes a spec change.

## Done when

- The report lists the range, the changed specs, and a table of every decision with its break, result (`killed` with the test name, `survived`, or `no code found`) and restore confirmed.
- Every survivor has a gap-test brief and, unless `no code found`, a saved break patch.
- The report says no host API call was made. It records the prompt revision `hardening@<version>`, from the first line of `agstd docs hardening`, plus `+skill:<name>@<rev>` as a skill states them (or `@unknown`) if one adapted it.
