source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[limits]
max_file_lines = 1000

[[exceptions]]
rule = "limits.max_file_lines"
scope = "generated/**"
date = "2026-12-02"
source = "https://example.invalid/decision"
instead = "Generated files are not split."
EOT
fx_rules raised-1000-lines.md
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_lines 850 generated/big.txt
git add generated/big.txt
