source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo fail
fx_docs_base
printf '# Bad\n' > bad.md
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'docs: bad'
