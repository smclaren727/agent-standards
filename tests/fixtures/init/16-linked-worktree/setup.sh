source "$FIXTURE_PACK/tools/lib.sh"
fx_init
printf 'readme\n' > README.md
git add -A
fx_commit - 2026-12-01T09:00:00+00:00 'docs: readme'
git worktree add -q ../wt -b wt
