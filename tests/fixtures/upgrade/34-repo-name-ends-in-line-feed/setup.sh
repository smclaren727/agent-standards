source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'Local note.\n' >> docs/agstd.md
nl=$'\n'
mkdir "$FIXTURE_ROOT/repo$nl"
cd "$FIXTURE_ROOT/repo$nl"
fx_starter_commit
printf 'Local note.\n' >> docs/agstd.md
