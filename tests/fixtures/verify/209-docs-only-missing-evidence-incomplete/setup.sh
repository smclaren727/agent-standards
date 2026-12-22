source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo 
fx_docs_base
printf '# Note\n' > NOTE.md
mkdir -p docs/specs
printf '# X\n' > docs/specs/2026-12-10-x.md
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'docs: change'
cp "$FIXTURE_CASE/run.sh" ../run.sh
