# AGENTS.md

This repo follows the agstd rules in [docs/agstd.md](docs/agstd.md).

## Project

The version changes only in a release, which the owner calls. A release change sets the version in `Cargo.toml`, the pin and the generated rules together, and the owner tags its trunk commit `vX.Y.Z`. A change to the generated rules, to `agstd.toml`'s schema or to an exit code waits for a release that raises the minor version.
