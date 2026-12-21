source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
fx_off workflow_lane 2026-12-02 >> agstd.toml
printf '# old\n' > docs/agstd.md
