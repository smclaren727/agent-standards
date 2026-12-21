source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git rm -q --cached agstd.toml
printf 'feat: add a\n' > ../msg
cp "$FIXTURE_CASE/run.sh" ../run.sh
