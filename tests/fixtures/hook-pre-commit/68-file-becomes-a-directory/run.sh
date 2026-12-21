agstd hook pre-commit
echo "exit $?"
git rm -q src/thing
mkdir src/thing
printf "a\n" > src/thing/a.txt
git add src/thing
agstd hook pre-commit
echo "exit $?"
