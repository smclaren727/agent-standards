source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cp "$FIXTURE_PACK/tools/daemon.py" daemon.py
cp daemon.py ../driver.py
cat > agstd.toml <<'EOT'
trunk = "main"

[[checks]]
name = "quiet"
group = "static"
kind = "check"
cmd = ["python3", "daemon.py", "empty-arg"]

[tests_policy]
no_tests_reason = "Fixture has no tests."
no_acceptance_reason = "Fixture has no acceptance."
EOT
git add -A
