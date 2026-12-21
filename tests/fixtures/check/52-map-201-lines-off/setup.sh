source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
fx_off arch_map 2026-12-02 >> agstd.toml
fx_rules comments-workflow_lane.md
fx_lines 201 ARCHITECTURE.md
git add -A
