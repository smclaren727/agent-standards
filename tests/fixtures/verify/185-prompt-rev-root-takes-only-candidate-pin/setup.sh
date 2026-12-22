source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo pass
printf 'v0.1.0\n' > .agstd-version
fx_docs_base
printf 'v0.2.0\n' > .agstd-version
fx_change one
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'feat: one'
cp "$FIXTURE_CASE/run.sh" ../run.sh
