source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[limits]
max_arch_lines = 250

[[exceptions]]
rule = "limits.max_arch_lines"
scope = "ARCHITECTURE.md"
date = "2026-12-01"
source = "https://example.invalid/map"
instead = "Split planned."
TOML
fx_rules raised-arch-250.md
fx_lines 250 ARCHITECTURE.md
git add -A
