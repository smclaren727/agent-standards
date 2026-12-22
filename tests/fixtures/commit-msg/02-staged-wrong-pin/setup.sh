source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'v0.0.9\n' > .agstd-version
git add .agstd-version
printf 'v0.2.0\n' > .agstd-version
printf 'feat: add a\n' > ../msg
