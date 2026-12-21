# This repo's agstd config at bootstrap

Status: Decided
Created: 2026-12-20

Owner, 2026-12-20: "Accept all (Recommended)".

- `clippy` is a `static` check that needs a `crates` setup (`cargo fetch --locked`, a private `CARGO_HOME` in the slot, `RUSTC_WRAPPER = ""`).
- `fmt` is a `static` check, added after bootstrap.
- `tests` is a `full` suite: `cargo test` through `tools/cargo-suite.py`, which writes the `agstd-json/v1` report.
- `no_acceptance_reason` is set.
- One `size_exempt`, `tests/fixtures/changelog/18-month-over-800-lines/expected.md`, with its exception: the fixture must exceed 800 lines to test the changelog's size exemption.
- `workflow_lane` stays on, and the root run's `undeclared` evidence is accepted as incomplete.
