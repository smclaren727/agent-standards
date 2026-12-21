source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'not toml = = \n' > agstd.toml
git add -A
printf 'feat: add a\n' > ../msg
