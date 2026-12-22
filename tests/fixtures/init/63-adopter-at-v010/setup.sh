source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git rm -q .githooks/pre-merge-commit
fx_commit - 2026-12-02T09:00:00+00:00 'chore: two hooks'
printf 'v0.1.0\n' > .agstd-version
printf '# old rules\n' > docs/agstd.md
git add -A
fx_commit - 2026-12-02T10:00:00+00:00 'chore: at v0.1.0'
cp "$FIXTURE_CASE/run.sh" ../run.sh
