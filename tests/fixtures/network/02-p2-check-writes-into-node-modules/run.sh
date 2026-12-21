export npm_config_cache="$TMPDIR/npm-cache"
trap 'rm -rf "$npm_config_cache"' EXIT
agstd hook pre-commit
echo "exit $?"
agstd hook pre-commit
echo "exit $?"
ls node_modules/lib | paste -sd, -
