source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cp "$FIXTURE_PACK/tools/escape.py" escape.py
cp escape.py ../driver.py
cat > agstd.toml <<'EOT'
trunk = "main"

[[checks]]
name = "lint"
group = "static"
kind = "check"
cmd = ["true"]
needs = ["deps"]

[[setup]]
name = "deps"
cmds = [["python3", "escape.py", "start", "setup"], ["python3", "escape.py", "start", "second"]]
inputs = ["escape.py"]
outputs = ["deps"]

[tests_policy]
no_tests_reason = "Fixture has no tests."
no_acceptance_reason = "Fixture has no acceptance."
EOT
git add -A
