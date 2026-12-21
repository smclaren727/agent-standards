agstd hook pre-commit
echo "exit $?"
git rm -q -r src/dir
printf "now a file\n" > src/dir
git add src/dir
agstd hook pre-commit
echo "exit $?"
