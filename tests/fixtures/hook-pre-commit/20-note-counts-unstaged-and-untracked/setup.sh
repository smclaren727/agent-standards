source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/nobad.sh <<'EOS'
if grep -q BAD src/work.txt; then echo "BAD found"; exit 1; fi
echo clean
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "nobad"
group = "static"
kind = "check"
cmd = ["sh", "scripts/nobad.sh"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change BAD
printf 'fixed\n' > src/work.txt
printf 'x\n' > a.tmp
printf 'y\n' > b.tmp
