source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git rm -q .githooks/pre-merge-commit
cp "$FIXTURE_CASE/run.sh" ../run.sh
