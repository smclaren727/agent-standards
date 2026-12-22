# Roadmap

Direction: the feature builds the owner wants.

## Testing ideas carried from the design

Ideas from the design's testing strategy that the Step 1 spec does not carry.

- **A targeted run for the inner loop.** A project declares how to run the smallest reliable set of tests for a change (one test, one path, the affected tests), and an agent reruns a failed test before widening. A targeted pass never counts as full coverage, as `verify` already enforces.
- **Choosing affected tests safely.** Selection that accounts for indirect dependencies, shared configuration, schemas and build changes, and widens the run when impact is unclear. Part of the targeted run.
- **Validation in the background.** Full checks run against a fixed commit in an isolated worktree while the agent works on something else; a failure becomes a fix task, and dependent work does not build on an unvalidated result where the risk is significant. Already carried: every result is bound to its candidate, config and environment, and the final candidate must pass.
- **Measuring testing cost.** A timing report built from verification results: time to first useful result, p50 and p95 of targeted runs, compile, setup and run time apart, time spent waiting, the flaky-test and rerun rate, cache effectiveness and regressions that got through, with per-project time targets. Today a result records only `duration_ms` per check.

## Still unverified

What the build could not show. Each item needs a test or a measurement before it is relied on.

- **Timing on Linux** for the three private repos used for timing; the step 5 timings ran on macOS only. They were measured before the signals change; that it leaves them unchanged is an inference, not a measurement.
- **Timing on two of those repos.** Their p95 figures were inflated by overlapping test runs; the ~1 s of overhead outside the rule pass is not split further; and the old binary's gap between a standalone `check --staged` (61 s) and a hook commit (30 s) is explained by Git's exec-path on `PATH` by correlation only (the batch read has since removed the gap).
- **Repos above 6,517 files.**
- **Git older than 2.41**: the reason text is unit-checked only.
- **Two worktrees running at once**: no fixture (one slot's lock wait is covered by fixtures 92 and 93).
- **NFS cache folders**: the best-effort snapshot lock is untested.
- **A sandbox whose PID 1 does not reap orphans**: the `hup` fixture assumes it does.
- **The pid-namespace check** in a real container with an inherited `/proc`: only the parse is unit-tested.
- **A daemon started through launchd or systemd**: documented as escaping, not tested.
- **The S8 leftover sweep**: the macOS kqueue recorder on a real `cargo build`; `ssh -o ControlPersist` as an escape example; the non-atomic baseline walk on Linux (a thread that execs between the `stat` and `task` reads is seen as dead for one pass); the macOS unique-id failure paths (checked by reading only); the fork chain under load on Linux.
- **Setup identity on Linux**: the identity bytes were compared against `libc::uname` on macOS only.
- **The slot cleanup**: no fixture runs it under `verify`, or a removal that fails.
- **The comment pass** did not cover about 970 fixture files.
- **The cause of the `changelog/18-month-over-800-lines` failures** (`fatal: could not parse HEAD` in its setup, and `history of 'main' is incomplete`). The first is consistent with Git's background maintenance losing the newest commit: under load the setup failed 1 of 12 runs with maintenance on and 0 of 12 with it off, and in the failed repository that commit was in no pack and no loose object remained. The fixtures now turn maintenance off. No failure was caught with tracing on, and the second error was not reproduced. The validator also took over four minutes in the runs that failed on 2026-12-21; in parallel parts it now takes about 84 seconds. If either error returns, the cause is something else.
- **`upgrade` midway**: the old binary's results partway through an upgrade are untested. No fixture runs two versions of the binary.
- **Fixture review depth**: about 198 of the original 218 fixture cases were checked by one reader only (the agreement test covered 20), and the 34 cases added in review rounds were written by one writer and checked only by running them.
- **The setup-demo table**: only its `docs/agstd.md` rows were run, not the `[[checks]]` rows; the third cold read's fixes to the docs topics were not re-read.
