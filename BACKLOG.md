# Backlog

Work set aside during a build, added with the pull request that set it aside.

- **A missing merge hook only warns.** `agstd check` warns when `.githooks/pre-merge-commit` is absent, so that repositories adopted at v0.1.0 keep passing, and `docs/agstd.md` does not name the hook. At the first version bump, name it in the generated rules and make a missing one a failure, and have the release tell adopters to run `agstd init`. Source: `docs/specs/2026-12-21-init-adopt.md` and the first adoption, 2026-12-21.

## Deferred

- **Scan `/proc` less often when a zombie cannot be reaped.** On Linux, while a check runs, a zombie agstd must leave alone (one it had before the check, or its own dead `git cat-file`) makes it list `/proc` every 5 ms. Correctness is unaffected and the case is rare. Wait about 100 ms after a scan that reaps nothing. Set aside from the `reap-orphans` fix: both reviews called it minor.
