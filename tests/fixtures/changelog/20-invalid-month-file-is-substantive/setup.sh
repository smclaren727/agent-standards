source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p docs/changelog
printf 'x\n' > docs/changelog/2026-13.md
git add -A
fx_commit c1 2026-12-02T09:00:00+00:00 'feat: add month thirteen'
printf 'y\n' > docs/changelog/2026-00.md
git add -A
fx_commit c2 2026-12-03T09:00:00+00:00 'update notes'
