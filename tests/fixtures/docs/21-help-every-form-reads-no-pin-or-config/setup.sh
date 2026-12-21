source "$FIXTURE_PACK/tools/lib.sh"
fx_init
printf 'nonsense\n' > .agstd-version
printf 'bogus = [\n' > agstd.toml
git add .agstd-version agstd.toml
cp "$FIXTURE_PACK/docs/20-help-every-form-outside-a-repo/help.txt" ../help.txt
cp "$FIXTURE_CASE/run.sh" ../run.sh
