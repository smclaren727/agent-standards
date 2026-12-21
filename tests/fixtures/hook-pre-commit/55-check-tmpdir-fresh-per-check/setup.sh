source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/one.sh <<'EOS'
echo x > "$TMPDIR/leftover"
EOS
fx_script scripts/two.sh <<'EOS'
echo "tmp entries: $(ls "$TMPDIR" | wc -l | tr -d " ")"
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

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
