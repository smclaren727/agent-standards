source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat >> agstd.toml <<'TOML'

[limits]
max_file_lines = 1000

[[exceptions]]
rule = "limits.max_file_lines"
scope = "generated/**"
date = "2026-12-01"
source = "https://example.invalid/x"
instead = "Fixture."
TOML
printf '# old\n' > docs/agstd.md
