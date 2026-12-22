source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo pass
fx_docs_base
fx_change one
fx_commit c1 2026-12-03T09:00:00+00:00 'feat: one'
cp "$FIXTURE_CASE/run.sh" ../run.sh
