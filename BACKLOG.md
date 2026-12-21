# Backlog

Work set aside during a build, added with the pull request that set it aside.

- **A missing merge hook only warns.** `agstd check` warns when `.githooks/pre-merge-commit` is absent, so that repositories adopted at v0.1.0 keep passing, and `docs/agstd.md` does not name the hook. At the first version bump, name it in the generated rules and make a missing one a failure, and have the release tell adopters to run `agstd init`. Source: `docs/plans/2026-12-21-init-adopt.md` and the first adoption, 2026-12-21.
- **Fixture `hook-pre-commit/112-leftover-daemon` can fail under load.** It failed once in a `verify` run while five jobs loaded the machine, and passed five of five alone on the merged code. Spec S8 says the macOS sweep can miss a process under full CPU load, so the fixture asserts more than the spec promises on a busy machine. Source: the verify-reasons build, 2026-12-21.

## Deferred
