export npm_config_cache="$TMPDIR/npm-cache"
trap 'rm -rf "$npm_config_cache"' EXIT
agstd hook pre-commit
echo "exit $?"
sed -i.bak 's/"version": "1.0.0"/"version": "1.1.0"/' vendor/lib/package.json
rm vendor/lib/package.json.bak
npm install --package-lock-only --offline --no-audit --no-fund > /dev/null 2>&1
git add vendor/lib/package.json package-lock.json
agstd hook pre-commit
echo "exit $?"
