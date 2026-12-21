source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/one.sh <<'EOS'
mkdir -p .cache; echo kept > .cache/x.txt
EOS
fx_script scripts/two.sh <<'EOS'
cat .cache/x.txt
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[paths]
cache_dirs = [".cache"]

[[checks]]
name = "one"
group = "static"
kind = "check"
cmd = ["sh", "scripts/one.sh"]

[[checks]]
name = "two"
group = "static"
kind = "check"
cmd = ["sh", "scripts/two.sh"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change staged
