source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cp "$FIXTURE_PACK/tools/escape.py" escape.py
cp escape.py ../driver.py
fx_script scripts/lint.sh <<'EOS'
exec python3 escape.py start python-sleep
EOS
cat > agstd.toml <<'EOC'
trunk = "main"

[[checks]]
name = "lint"
group = "static"
kind = "check"
cmd = ["sh", "scripts/lint.sh"]

[tests_policy]
no_tests_reason = "Fixture has no tests."
no_acceptance_reason = "Fixture has no acceptance."
EOC
git add -A
