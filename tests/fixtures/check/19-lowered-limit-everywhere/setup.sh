source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[limits]
max_file_lines = 500
TOML
fx_rules lowered-500-lines.md
fx_lines 500 src/a.txt
fx_lines 501 src/b.txt
git add -A
