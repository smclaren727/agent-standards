source "$FIXTURE_PACK/tools/lib.sh"
fx_host
fx_starter_commit
mkdir -p scripts src
fx_script scripts/far.sh <<'EOS'
echo "far ran"
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "far"
group = "static"
kind = "check"
cmd = ["sh", "scripts/far.sh"]
host = "$OTHER_FAMILY"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change staged
