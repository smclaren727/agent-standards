source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mv .githooks/pre-commit hook-real
ln -s ../hook-real .githooks/pre-commit
git add -A
