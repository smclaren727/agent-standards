source "$FIXTURE_PACK/tools/lib.sh"
fx_init
printf 'readme\n' > README.md
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'docs: readme'
git branch base
fx_starter
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: adopt agstd'
