source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[paths]
size_exempt = ["vendor/**"]

[[exceptions]]
rule = "paths.size_exempt"
scope = "vendor/**"
date = "2026-02-30"
source = "https://example.invalid/x"
instead = "Nothing."
TOML
git add -A
