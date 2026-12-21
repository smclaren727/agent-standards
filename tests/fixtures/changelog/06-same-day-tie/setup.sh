source "$FIXTURE_PACK/tools/lib.sh"
fx_init
fx_starter
git add -A
fx_commit root 2026-12-01T09:00:00+00:00 'chore: adopt agstd'
fx_change a; fx_commit A 2026-12-05T12:00:00+00:00 'feat: a'
fx_change b; fx_commit B 2026-12-05T12:00:00+00:00 'feat: b'
fx_change c; fx_commit C 2026-12-05T08:00:00+00:00 'fix: c'
