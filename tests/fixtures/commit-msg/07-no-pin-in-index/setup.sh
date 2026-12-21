source "$FIXTURE_PACK/tools/lib.sh"
fx_init
printf 'x\n' > a
git add a
printf 'feat: add a\n' > ../msg
