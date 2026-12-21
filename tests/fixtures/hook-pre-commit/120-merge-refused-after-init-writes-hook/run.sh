agstd init > /dev/null
git add .githooks/pre-merge-commit
git commit -q --no-verify -m 'chore: add the merge hook'
before=$(git rev-parse HEAD)
out=$(git merge --no-ff -m "Merge branch 'side'" -m "feat: bring in side" side 2>&1)
echo "merge exit $?"
after=$(git rev-parse HEAD)
if [ "$before" = "$after" ]; then echo "head unmoved"; else echo "head moved"; fi
echo "$out" | grep -E '^(run no-bad: fail, exit 1 \(unconfined\)|hook: [0-9a-z ]+|fail: .*|Not committing merge.*)$'
