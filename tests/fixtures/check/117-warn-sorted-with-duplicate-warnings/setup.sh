source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git rm -q .githooks/pre-merge-commit
fx_commit - 2026-12-02T09:00:00+00:00 'chore: adopt agstd with two hooks'
printf '# Todo\n\nSee [backlog](BACKLOG.md).\n' > TODO.md
printf 'stuff\n' > concepts.md
git add -A
