source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/t.sh <<'EOS'
if [ -e "$HANGFLAG" ]; then
  echo stray > stray.txt
  echo x > "$TMPDIR/leftover"
  sleep 300 &
  echo $! > "$PIDFILE"
  sleep 300
fi
echo "t ok"
EOS
fx_script scripts/view.sh <<'EOS'
entries=$(ls -A "$TMPDIR" | wc -l | tr -d ' ')
echo "status: $(git status --porcelain | tr '\n' '|')"
if [ ! -e stray.txt ]; then echo "no stray file"; fi
if [ -e "${PIDFILE:-/nonexistent}" ]; then
  sleep 1
  if kill -0 "$(cat "$PIDFILE")" 2>/dev/null; then echo "process alive"; else echo "no leftover process"; fi
fi
echo "tmp entries: $entries"
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "t"
group = "static"
kind = "check"
cmd = ["sh", "scripts/t.sh"]
timeout_secs = 1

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
cp "$FIXTURE_CASE/run.sh" ../run.sh
