source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo pass
mkdir -p tests
printf 'one\n' > tests/gone.md
fx_docs_base
git rm -q tests/gone.md
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'docs: change'
cp "$FIXTURE_CASE/run.sh" ../run.sh
