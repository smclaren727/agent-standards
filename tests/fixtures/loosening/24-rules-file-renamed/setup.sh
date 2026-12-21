source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git mv docs/agstd.md other.md
fx_commit head 2026-12-03T09:00:00+00:00 'chore: move rules'
