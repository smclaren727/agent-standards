out=$(git merge --no-ff -m "Merge branch 'side'" -m "feat: bring in side" side 2>&1)
echo "merge exit $?"
echo "parents $(git rev-list --parents -n 1 HEAD | wc -w | tr -d ' ')"
git log -1 --format=%s
