source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[paths]
size_exempt = ["AGENTS.md"]

[[exceptions]]
rule = "paths.size_exempt"
scope = "AGENTS.md"
date = "2026-12-01"
source = "https://example.invalid/handbook"
instead = "Handbook kept whole."
TOML
fx_pad AGENTS.md 9000
git add -A
