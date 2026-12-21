source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/fmt.sh <<'EOS'
exit 0
EOS
fx_script scripts/build.sh <<'EOS'
echo boom >&2
exit 3
EOS
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "fmt"
group = "static"
kind = "check"
cmd = ["sh", "scripts/fmt.sh"]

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
printf 'a\n' > src/a.txt
git add src/a.txt
fx_commit c1 2026-12-03T09:00:00+00:00 'feat: add a'
fx_record head HEAD
fx_record tree 'HEAD^{tree}'
fx_cfgdigest cfgdig HEAD
