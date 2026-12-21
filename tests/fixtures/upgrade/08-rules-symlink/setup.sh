source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mv docs/agstd.md docs/real.md
ln -s real.md docs/agstd.md
