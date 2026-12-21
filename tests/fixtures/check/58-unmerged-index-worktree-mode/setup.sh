source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git checkout -q -b side
printf '# Roadmap\n\nSide.\n' > ROADMAP.md
git add -A
fx_commit - 2026-12-02T09:00:00+00:00 'docs: side'
git checkout -q main
printf '# Roadmap\n\nMain.\n' > ROADMAP.md
git add -A
fx_commit - 2026-12-02T10:00:00+00:00 'docs: main'
GIT_AUTHOR_DATE=2026-12-03T00:00:00+00:00 GIT_COMMITTER_DATE=2026-12-03T00:00:00+00:00 git merge -q side >/dev/null 2>&1 || true
