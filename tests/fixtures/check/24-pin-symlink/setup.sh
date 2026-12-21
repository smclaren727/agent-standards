source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mv .agstd-version pin.txt
ln -s pin.txt .agstd-version
git add -A
