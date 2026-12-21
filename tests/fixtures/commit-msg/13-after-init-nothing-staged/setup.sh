source "$FIXTURE_PACK/tools/lib.sh"
fx_init
fx_starter
fx_hooks_on
printf 'feat: add a\n' > ../msg
cp "$FIXTURE_CASE/run.sh" ../run.sh
