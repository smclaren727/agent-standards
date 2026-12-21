source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[paths]
size_exempt = ["ARCHITECTURE.md"]

[[exceptions]]
rule = "paths.size_exempt"
scope = "ARCHITECTURE.md"
date = "2026-12-01"
source = "https://example.invalid/map"
instead = "Map kept whole."
TOML
fx_lines 300 ARCHITECTURE.md
git add -A
