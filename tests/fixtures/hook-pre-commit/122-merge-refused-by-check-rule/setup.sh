source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "no-bad"
group = "static"
kind = "check"
cmd = ["sh", "-c", "test ! -e bad"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
git checkout -q -b side
mkdir -p $(dirname docs/plans/notes.md)
printf 'x\n' > docs/plans/notes.md
git add docs/plans/notes.md
fx_commit side 2026-12-03T09:00:00+00:00 'feat: side'
git checkout -q main
fx_change main-moves
fx_commit main2 2026-12-04T09:00:00+00:00 'feat: main moves'
fx_hooks_on
cp "$FIXTURE_CASE/run.sh" ../run.sh
