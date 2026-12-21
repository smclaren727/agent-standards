source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'v0.0.9\n' > .agstd-version
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
printf 'v0.1.0\n' > .agstd-version
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
