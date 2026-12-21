source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
fx_lines 800 src/a.txt
git add src/a.txt
fx_commit - 2026-12-02T09:00:00+00:00 'feat: a'
fx_lines 801 src/a.txt
