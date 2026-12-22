source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'v0.1.0\n' > .agstd-version
cp "$FIXTURE_CASE/run.sh" ../run.sh
