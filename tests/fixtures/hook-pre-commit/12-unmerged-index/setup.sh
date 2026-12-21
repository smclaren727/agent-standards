source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/lint.sh <<'EOS'
echo "lint ok"
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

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
git switch -q -c side
printf 'side\n' > src/work.txt
git add src/work.txt
fx_commit - 2026-12-03T09:00:00+00:00 'feat: side'
git switch -q main
printf 'main\n' > src/work.txt
git add src/work.txt
fx_commit - 2026-12-03T10:00:00+00:00 'feat: main'
git -c core.hooksPath=/dev/null merge -q side >/dev/null 2>&1 || true
