source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo pass
fx_docs_base
printf '# Note\n' > NOTE.md
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'docs: change'
fx_mkresult --base "$(git rev-parse HEAD~1)" --set '/checks/2/status="skipped"' --set '/checks/2/skip_reason="docs_only"' --set '/checks/2/exit_code=null' --set '/checks/2/confinement=null' --set '/checks/2/suite_report=null' --set '/status="fail"' --set '/coverage_claim="none"' --set '/checks/1/status="fail"' --set '/checks/1/exit_code=1'
rm -f "$FIXTURE_ROOT/ran"
git clone -q . ../clone2
cp "$FIXTURE_CASE/run.sh" ../run.sh
