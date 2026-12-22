source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo 
fx_docs_base
mkdir -p src
printf 'a\n' > src/a.txt
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'docs: change'
git rm -q src/a.txt
printf '# Note\n' > NOTE.md
git add -A
fx_commit c2 2026-12-04T09:00:00+00:00 'docs: undo and note'
cp "$FIXTURE_CASE/run.sh" ../run.sh
