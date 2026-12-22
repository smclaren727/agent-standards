source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo pass
fx_docs_base
cp "$FIXTURE_CASE/run.sh" ../run.sh
