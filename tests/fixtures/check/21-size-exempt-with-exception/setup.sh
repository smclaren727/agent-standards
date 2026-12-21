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
date = "2026-12-01"
source = "https://example.invalid/vendor"
instead = "Vendored code is replaced, not edited."
TOML
fx_lines 2000 vendor/lib/x.js
git add -A
