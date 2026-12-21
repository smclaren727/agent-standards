source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p docs/specs/assets docs/plans docs/decisions docs/notes
: > docs/specs/foo.md
: > docs/plans/2026-02-30-x.md
: > docs/decisions/2026-12-19-Topic.md
: > docs/specs/2026-12-19-good-topic.md
: > docs/specs/assets/x.png
: > docs/specs/2026-12-19-x.txt
: > docs/notes/foo.md
: > docs/plans/2024-02-29-leap-day.md
git add -A
