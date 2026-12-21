source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/c.sh <<'EOS'
echo c
EOS
fx_script scripts/a.sh <<'EOS'
echo a
EOS
fx_script scripts/b.sh <<'EOS'
echo b
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "c"
group = "static"
kind = "check"
cmd = ["sh", "scripts/c.sh"]

[[checks]]
name = "a"
group = "static"
kind = "check"
cmd = ["sh", "scripts/a.sh"]

[[checks]]
name = "b"
group = "static"
kind = "check"
cmd = ["sh", "scripts/b.sh"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change staged
