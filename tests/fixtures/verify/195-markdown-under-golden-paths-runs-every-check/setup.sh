source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo pass
printf '\n[paths]\ngolden_paths = ["golden/**"]\n' >> agstd.toml
fx_docs_base
mkdir -p golden
printf '# Out\n' > golden/out.md
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'docs: change'
cp "$FIXTURE_CASE/run.sh" ../run.sh
