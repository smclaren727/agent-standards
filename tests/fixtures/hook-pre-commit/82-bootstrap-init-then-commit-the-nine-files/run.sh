agstd init
git add -A
git commit -q -m 'chore: adopt agstd'
echo "commit exit $?"
git log --format=%s
