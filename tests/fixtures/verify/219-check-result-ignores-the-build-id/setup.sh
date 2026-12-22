source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo pass
fx_docs_base
mkdir -p src
printf 'a\n' > src/a.txt
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'docs: change'
fx_mkresult --base "$(git rev-parse HEAD~1)" --set '/agstd_build="000000000000"'
rm -f "$FIXTURE_ROOT/ran"
git clone -q . ../clone2
cp "$FIXTURE_CASE/run.sh" ../run.sh
