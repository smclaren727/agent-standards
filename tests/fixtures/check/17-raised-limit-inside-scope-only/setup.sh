source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[limits]
max_file_lines = 1000

[[exceptions]]
rule = "limits.max_file_lines"
scope = "generated/**"
date = "2026-12-01"
source = "https://example.invalid/generated"
instead = "Generated files are reviewed by diff."
TOML
fx_rules raised-1000-lines.md
fx_lines 900 generated/a.txt
fx_lines 1001 generated/c.txt
fx_lines 850 src/b.txt
git add -A
