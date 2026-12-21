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
git switch -q -c side
mkdir -p src
printf 'side\n' > src/work.txt
git add src/work.txt
fx_commit - 2026-12-03T09:00:00+00:00 'feat: side'
git switch -q main
mkdir -p src
printf 'main\n' > src/work.txt
git add src/work.txt
fx_commit - 2026-12-03T10:00:00+00:00 'feat: main'
git -c core.hooksPath=/dev/null merge -q side >/dev/null 2>&1 || true
