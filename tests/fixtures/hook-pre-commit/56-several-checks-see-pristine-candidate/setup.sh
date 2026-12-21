source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/dirty.sh <<'EOS'
echo junk >> src/work.txt; echo stray > stray.txt
EOS
fx_script scripts/view.sh <<'EOS'
echo "status: $(git status --porcelain | tr "\n" "|")"; if [ -e stray.txt ]; then echo stray-present; else echo no-stray; fi; tail -n 1 src/work.txt
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "dirty"
group = "static"
kind = "check"
cmd = ["sh", "scripts/dirty.sh"]

[[checks]]
name = "view"
group = "static"
kind = "check"
cmd = ["sh", "scripts/view.sh"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change staged
