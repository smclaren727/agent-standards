source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo pass
fx_docs_base
printf '# Readme\n' > README.md
mkdir -p src
printf 'a\n' > src/a.txt
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'docs: change'
cp "$FIXTURE_CASE/run.sh" ../run.sh
