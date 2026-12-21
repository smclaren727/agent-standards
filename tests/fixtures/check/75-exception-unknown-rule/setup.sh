source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[[exceptions]]
rule = "comments.everything"
scope = "**"
date = "2026-12-01"
source = "https://example.invalid/x"
instead = "Nothing."
TOML
git add -A
