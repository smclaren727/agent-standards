source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git checkout -q -b side
fx_change side
fx_commit side 2026-12-02T09:00:00+00:00 'feat: side'
git checkout -q main
fx_change main
fx_commit head 2026-12-03T09:00:00+00:00 'feat: main'
