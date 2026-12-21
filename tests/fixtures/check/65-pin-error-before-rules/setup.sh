source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'v0.0.9\n' > .agstd-version
fx_lines 900 big.txt
rm BACKLOG.md
git add -A
