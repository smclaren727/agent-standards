source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git rm -q --cached .githooks/pre-merge-commit
cp -p .githooks/pre-merge-commit ../hook.bak
cp "$FIXTURE_CASE/run.sh" ../run.sh
