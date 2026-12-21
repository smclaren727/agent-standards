source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/slow.sh <<'EOS'
sleep 5
EOS
fx_script scripts/after.sh <<'EOS'
echo after
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "slow"
group = "static"
kind = "check"
cmd = ["sh", "scripts/slow.sh"]
timeout_secs = 1

[[checks]]
name = "after"
group = "static"
kind = "check"
cmd = ["sh", "scripts/after.sh"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change staged
