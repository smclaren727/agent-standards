source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "quiet"
group = "static"
kind = "check"
cmd = ["true"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
cp "$FIXTURE_CASE/run.sh" ../run.sh
