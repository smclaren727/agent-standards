source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo pass
# the suite has a tracked test, so paths.test_paths matches
mkdir tests
echo case > tests/case.txt
fx_docs_base
git rm -q .githooks/pre-merge-commit
