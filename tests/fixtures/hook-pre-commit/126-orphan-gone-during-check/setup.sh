source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
fx_script scripts/lint.sh <<'EOS'
orphan() {
  (
    sleep 300 &
    echo $! > "$TMPDIR/pid"
  )
  kill "-$1" "$(cat "$TMPDIR/pid")"
}
if [ "$(uname)" = Linux ]; then orphan 34; fi
orphan 9
pid="$(cat "$TMPDIR/pid")"
tries=0
while kill -0 "$pid" 2>/dev/null; do
  tries=$((tries + 1))
  if [ "$tries" -gt 100 ]; then
    echo "orphan still there" >&2
    exit 1
  fi
  sleep 0.1
done
echo "orphan gone" >&2
EOS
cat > agstd.toml <<'EOC'
trunk = "main"

[[checks]]
name = "lint"
group = "static"
kind = "check"
cmd = ["sh", "scripts/lint.sh"]

[tests_policy]
no_tests_reason = "Fixture has no tests."
no_acceptance_reason = "Fixture has no acceptance."
EOC
git add -A
