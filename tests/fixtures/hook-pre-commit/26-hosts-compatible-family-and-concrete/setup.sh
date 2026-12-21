source "$FIXTURE_PACK/tools/lib.sh"
fx_host
fx_starter_commit
mkdir -p scripts src
fx_script scripts/fam.sh <<'EOS'
echo fam
EOS
fx_script scripts/conc.sh <<'EOS'
echo conc
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "fam"
group = "static"
kind = "check"
cmd = ["sh", "scripts/fam.sh"]
host = "$OTHER_FAMILY"

[[checks]]
name = "conc"
group = "static"
kind = "check"
cmd = ["sh", "scripts/conc.sh"]
host = "$OTHER_HOST"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change staged
