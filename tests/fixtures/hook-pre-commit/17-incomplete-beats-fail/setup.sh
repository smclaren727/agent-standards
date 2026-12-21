source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/bad.sh <<'EOS'
exit 1
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "bad"
group = "static"
kind = "check"
cmd = ["sh", "scripts/bad.sh"]

[[checks]]
name = "tool"
group = "static"
kind = "check"
cmd = ["agstd-fixture-no-such-tool"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change staged
