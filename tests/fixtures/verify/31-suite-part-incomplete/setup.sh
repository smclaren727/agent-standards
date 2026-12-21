source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/tests.sh <<'EOS'
cat > "$AGSTD_SUITE_REPORT" <<'JSON'
{"schema":"agstd-json/v1","completed":true,"selection":null,"counts":{"executed":3,"passed":3,"failed":0,"skipped":0,"todo":0,"cancelled":0},"empty_reason":null,"parts":[{"name":"unit","completed":false,"counts":{"executed":3,"passed":3,"failed":0,"skipped":0,"todo":0,"cancelled":0}},{"name":"doctests","completed":true,"counts":{"executed":0,"passed":0,"failed":0,"skipped":0,"todo":0,"cancelled":0}}]}
JSON
EOS
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "tests"
group = "full"
kind = "suite"
cmd = ["sh", "scripts/tests.sh"]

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
