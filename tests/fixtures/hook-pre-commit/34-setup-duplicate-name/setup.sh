source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/lint.sh <<'EOS'
exit 0
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[setup]]
name = "deps"
cmds = [["sh", "scripts/install.sh"]]
inputs = ["vendor/**", "lock.txt", "scripts/install.sh"]
outputs = ["installed"]

[[setup]]
name = "deps"
cmds = [["sh", "scripts/install.sh"]]
inputs = ["vendor/**", "lock.txt", "scripts/install.sh"]
outputs = ["installed"]

[[checks]]
name = "lint"
group = "static"
kind = "check"
cmd = ["sh", "scripts/lint.sh"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change staged
