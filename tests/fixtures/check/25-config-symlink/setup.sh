source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mv agstd.toml cfg.toml
ln -s cfg.toml agstd.toml
git add -A
