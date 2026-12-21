source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'v0.1.0\nv0.2.0\n' > .agstd-version
git add -A
