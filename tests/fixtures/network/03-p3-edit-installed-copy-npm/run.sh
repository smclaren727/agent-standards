export npm_config_cache="$TMPDIR/npm-cache"
trap 'rm -rf "$npm_config_cache"' EXIT
agstd hook pre-commit
echo "exit $?"
echo 'module.exports = "edited";' > node_modules/lib/index.js
agstd hook pre-commit
echo "exit $?"
