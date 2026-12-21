source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mv .githooks/pre-merge-commit hook-real
ln -s ../hook-real .githooks/pre-merge-commit
git add -A
