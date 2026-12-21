# Backlog

Work set aside during a build, added with the pull request that set it aside.

- **The setup docs have two gaps.** (1) The `[[checks]]` and `[[setup]]` fields have no single reference: `tools`, `needs`, `outputs`, `env` and `cache_dirs` are described only in spec C.12, and `workflow` and the shape of `outside_inputs` nowhere a user reads. (2) `agstd docs setup-demo` never says that a check sees only the committed or staged candidate, so an agent whose hook fails for a missing `node_modules` has to find the "Checks that need installed dependencies" section unaided, and `src/docs/rules.md` does not point to it. Source: first adoption, 2026-12-21, and a review note.
- **The merge hook is unnamed and optional.** `check` prints `warn: .githooks/pre-merge-commit: missing; agstd init writes it` in a repository adopted with two hooks, but neither `docs/agstd.md` nor any `agstd docs` topic names that hook. It is a warning so that repositories adopted at v0.1.0 keep passing. At the first version bump, name it in the rules and make a missing one a failure, and have the release tell adopters to run `agstd init`. Source: `docs/plans/2026-12-21-init-adopt.md` and the first adoption, 2026-12-21.
- **Fixture `hook-pre-commit/112-leftover-daemon` can fail under load.** It failed once in a `verify` run while five jobs loaded the machine, and passed five of five alone on the merged code. Spec S8 says the macOS sweep can miss a process under full CPU load, so the fixture asserts more than the spec promises on a busy machine. Source: the verify-reasons build, 2026-12-21.

## Deferred
