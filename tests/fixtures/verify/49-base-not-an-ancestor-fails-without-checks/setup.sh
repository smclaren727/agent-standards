source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/build.sh <<'EOS'
exit 0
EOS
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "build"
group = "full"
kind = "check"
cmd = ["sh", "scripts/build.sh"]

[tests_policy]
no_tests_reason = "Fixture has no tests."
no_acceptance_reason = "Fixture has no acceptance."
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure verification'
git switch -q -c feature
mkdir -p src
printf 'a\n' > src/a.txt
git add src/a.txt
fx_commit c1 2026-12-03T09:00:00+00:00 'feat: add a'
git switch -q main
git switch -q -c other
mkdir -p src
printf 'o\n' > src/o.txt
git add src/o.txt
fx_commit other 2026-12-03T09:30:00+00:00 'feat: other'
git switch -q feature
fx_record head HEAD
fx_record tree 'HEAD^{tree}'
fx_cfgdigest cfgdig HEAD
