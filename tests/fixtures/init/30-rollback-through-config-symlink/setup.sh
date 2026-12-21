source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mv .git/config ../shared-config
ln -s ../../shared-config .git/config
