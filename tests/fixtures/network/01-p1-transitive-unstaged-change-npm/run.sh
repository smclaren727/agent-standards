export npm_config_cache="$TMPDIR/npm-cache"
trap 'rm -rf "$npm_config_cache"' EXIT
agstd hook pre-commit
echo "exit $?"
