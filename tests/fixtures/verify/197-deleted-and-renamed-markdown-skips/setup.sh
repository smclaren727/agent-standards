source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo 
mkdir -p docs/notes
printf 'one\n' > docs/notes/gone.md
printf 'two\nthree\n' > docs/notes/old.md
fx_docs_base
git rm -q docs/notes/gone.md
git mv docs/notes/old.md docs/notes/new.md
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'docs: change'
cp "$FIXTURE_CASE/run.sh" ../run.sh
