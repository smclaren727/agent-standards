source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git rm -q .githooks/pre-merge-commit
fx_commit - 2026-12-02T09:00:00+00:00 'chore: two hooks'
mkdir -p .githooks
printf 'junk\n' > .githooks/pre-merge-commit
printf 'v0.1.0\n' > .agstd-version
