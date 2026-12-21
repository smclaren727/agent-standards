source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
rm .git/config
ln -s ../../shared-config .git/config
