# Sourced after lib.sh. A repository with a silent static check `lint` (fails when
# bad.md exists) and a full suite `tests` that leaves $FIXTURE_ROOT/ran behind.
# fx_docs_repo [pass|fail]: write it, uncommitted, the suite table last in agstd.toml.
# fx_docs_base: commit it as `base` and switch to `feature`.
fx_docs_repo() {
  fx_starter_commit
  mkdir -p scripts
  fx_script scripts/lint.sh <<'EOS'
[ ! -e bad.md ]
EOS
  if [ "${1:-fail}" = pass ]; then
    fx_script scripts/suite.sh <<'EOS'
echo ran > "$FIXTURE_ROOT/ran"
printf '{"schema":"agstd-json/v1","completed":true,"selection":null,"counts":{"executed":1,"passed":1,"failed":0,"skipped":0,"todo":0,"cancelled":0},"empty_reason":null}\n' > "$AGSTD_SUITE_REPORT"
EOS
  else
    fx_script scripts/suite.sh <<'EOS'
echo ran > "$FIXTURE_ROOT/ran"
exit 1
EOS
  fi
  cat > agstd.toml <<'EOT'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = "Fixture has no acceptance."

[[checks]]
name = "lint"
group = "static"
kind = "check"
cmd = ["sh", "scripts/lint.sh"]

[[checks]]
name = "tests"
group = "full"
kind = "suite"
cmd = ["sh", "scripts/suite.sh"]
EOT
}

fx_docs_base() {
  git add -A
  fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure verification'
  git switch -q -c feature
}
