source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/nobad.sh <<'EOS'
if grep -q BAD src/work.txt; then exit 1; fi
EOS
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "nobad"
group = "full"
kind = "check"
cmd = ["sh", "scripts/nobad.sh"]

[tests_policy]
no_tests_reason = "Fixture has no tests."
no_acceptance_reason = "Fixture has no acceptance."
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure verification'
git switch -q -c feature
printf 'good\n' > src/work.txt
git add src/work.txt
fx_commit c1 2026-12-03T09:00:00+00:00 'feat: add work'
printf 'BAD\n' >> src/work.txt
printf 'staged\n' > src/s.txt
git add src/s.txt
fx_lines 801 src/big.txt
fx_record head HEAD
fx_record tree 'HEAD^{tree}'
fx_cfgdigest cfgdig HEAD
