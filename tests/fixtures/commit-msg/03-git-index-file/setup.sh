source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
GIT_INDEX_FILE=../alt.idx git read-tree HEAD
printf 'v0.0.9\n' > .agstd-version
git add .agstd-version
printf 'feat: add a\n' > ../msg
