agstd docs setup-demo > ../t; echo "exit $?"
for p in 'Comments, where a check is marked' 'Documentation-only' 'Merge hook' 'fail: .githooks/pre-merge-commit: missing; agstd init writes it'; do
  if grep -qF -- "$p" ../t; then echo "has $p"; else echo "lacks $p"; fi
done
rm ../t
