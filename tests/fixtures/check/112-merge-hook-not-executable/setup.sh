source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git update-index --chmod=-x .githooks/pre-merge-commit
