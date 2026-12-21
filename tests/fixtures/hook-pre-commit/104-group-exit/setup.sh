source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'EOT'
trunk = "main"

[[checks]]
name = "quiet"
group = "static"
kind = "check"
cmd = ["sh", "-c", "i=0; while [ $i -lt 20 ]; do sleep 30 & i=$((i+1)); done; exit 0"]

[tests_policy]
no_tests_reason = "Fixture has no tests."
no_acceptance_reason = "Fixture has no acceptance."
EOT
git add -A
