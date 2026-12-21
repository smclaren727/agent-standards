source "$FIXTURE_PACK/tools/lib.sh"
fx_init
fx_starter
git add -A
fx_commit root 2026-12-01T09:00:00+00:00 'chore: adopt agstd'
fx_commit e 2026-12-02T09:00:00+00:00 'feat: empty'
