source "$FIXTURE_PACK/tools/lib.sh"
fx_init ../origin
(cd ../origin && fx_starter && git add -A && fx_commit - 2026-12-01T09:00:00+00:00 'chore: adopt agstd' && fx_change a && fx_commit - 2026-12-02T09:00:00+00:00 'feat: a' && fx_change b && fx_commit - 2026-12-03T09:00:00+00:00 'feat: b')
git clone -q --depth 1 "file://$FIXTURE_ROOT/origin" .
