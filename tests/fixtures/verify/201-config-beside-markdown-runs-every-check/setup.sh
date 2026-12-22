source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo pass
fx_docs_base
printf '# Note\n' > NOTE.md
printf '\n[limits]\nmax_file_lines = 700\n' >> agstd.toml
cp "$FIXTURE_PACK/rules/comments-arch_map-workflow_lane.md" docs/agstd.md
sed 's/below 800 lines and/below 700 lines and/' docs/agstd.md > ../rules && cat ../rules > docs/agstd.md && rm ../rules
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'docs: change'
cp "$FIXTURE_CASE/run.sh" ../run.sh
