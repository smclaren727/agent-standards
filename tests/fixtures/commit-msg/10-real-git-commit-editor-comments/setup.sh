source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir ../hooks
cp .githooks/commit-msg ../hooks/
git config core.hooksPath "$FIXTURE_ROOT/hooks"
printf 'a\n' > a.txt
git add a.txt
