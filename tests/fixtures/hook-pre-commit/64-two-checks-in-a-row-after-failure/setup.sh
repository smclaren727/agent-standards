source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/view.sh <<'EOS'
if grep -q BAD src/work.txt; then
  echo junk >> src/work.txt
  echo stray > stray.txt
  echo x > "$TMPDIR/leftover"
  echo failing
  exit 1
fi
echo ok
entries=$(ls -A "$TMPDIR" | wc -l | tr -d ' ')
echo "status: $(git status --porcelain | tr '\n' '|')"
ls -A | grep -v '^\.git$' | paste -sd, -
echo "tmp entries: $entries"
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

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
fx_change BAD
cp "$FIXTURE_CASE/run.sh" ../run.sh
