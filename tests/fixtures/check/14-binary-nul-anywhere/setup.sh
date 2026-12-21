source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
fx_lines 2000 data.bin
printf 'x\000y\n' >> data.bin
git add -A
