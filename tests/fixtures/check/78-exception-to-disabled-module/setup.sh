source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[[exceptions]]
rule = "comments.build_data"
scope = "src/**"
date = "2026-12-01"
source = "https://example.invalid/x"
instead = "Moving next week."
TOML
fx_off comments 2026-12-02 >> agstd.toml
git add -A
