source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'v0.2.0\nv0.3.0\n' > .agstd-version
git add -A
