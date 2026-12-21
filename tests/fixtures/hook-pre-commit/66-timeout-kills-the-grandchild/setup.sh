source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/hang.sh <<'EOS'
sleep 300 &
echo $! > "$PIDFILE"
sleep 300
EOS
fx_script scripts/probe.sh <<'EOS'
sleep 1
if kill -0 "$(cat "$PIDFILE")" 2>/dev/null; then echo "grandchild alive"; else echo "grandchild gone"; fi
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "hang"
group = "static"
kind = "check"
cmd = ["sh", "scripts/hang.sh"]
timeout_secs = 1

[[checks]]
name = "probe"
group = "static"
kind = "check"
cmd = ["sh", "scripts/probe.sh"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change staged
cp "$FIXTURE_CASE/run.sh" ../run.sh
