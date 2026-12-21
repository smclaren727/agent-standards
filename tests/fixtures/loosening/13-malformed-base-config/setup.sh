source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'trunk = \n' > agstd.toml
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
TOML
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
