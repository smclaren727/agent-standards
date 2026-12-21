source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git branch base
cat > agstd.toml <<'TOML'
trunk = "develop"

[tests_policy]
no_tests_reason = "Docs only."
no_acceptance_reason = ""

[paths]
golden_paths = ["golden/**"]
TOML
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
