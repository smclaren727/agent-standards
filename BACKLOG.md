# Backlog

Work set aside during a build, added with the pull request that set it aside.

- **Upgrade the two adopters to v0.2.0.** agent-owner and agent-ui-native are pinned at v0.1.0. After the release, each runs `agstd upgrade` and `agstd init`, names its comment check or accepts the warning, and lists the Markdown its tests read in `paths.test_reads`; agent-owner's CI installs the tag in place of commit `feafc83`. It is the first upgrade between two versions, so record each command's output. Work in those two repositories, not this one. Source: `docs/plans/2026-12-22-release-0-2-0.md`.

## Deferred

- **Scan `/proc` less often when a zombie cannot be reaped.** On Linux, while a check runs, a zombie agstd must leave alone (one it had before the check, or its own dead `git cat-file`) makes it list `/proc` every 5 ms. Correctness is unaffected and the case is rare. Wait about 100 ms after a scan that reaps nothing. Set aside from the `reap-orphans` fix: both reviews called it minor.
- **Name the version in one place in the fixture pack.** 218 fixture files name the version, so every release rewrites them. One place for it would make a release a one-line change. Set aside from `docs/specs/2026-12-22-release-0-2-0.md`.
- **Tell a blob Git does not have from a path that is absent.** In a partial clone that lacks the base's blobs, agstd reads an unreadable base file as missing. So `verify` fails a prompt at the base's pin, `loosening` reports an invalid base config, and `--check-result` refuses genuine results as malformed (exit 2). Fix it in the Git layer, and never answer `ok` for a pass whose prompts rest on a pin that cannot be read. Nothing is wrongly accepted today. Set aside from `docs/specs/2026-12-22-release-0-2-0.md`: found in review, ruled not a blocker.
- **Make `hook-pre-commit/108` hold under load.** It fails now and then on a busy Mac: a `/bin/sleep` whose parent exits before agstd lists it escapes the cleanup, a limit `agstd docs setup-demo` documents. It failed four of the full runs made for `docs/specs/2026-12-22-release-0-2-0.md`, one of them on v0.1.0's code, and passed each rerun.
- **Say in the procedures that `verify` can skip `full` checks.** `agstd docs lane` step 15 and `agstd docs comment-pass` still say it runs every check; a documentation-only range skips the `full` ones. Set aside from `docs/specs/2026-12-22-release-0-2-0.md`.
