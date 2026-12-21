agstd hook pre-commit
echo "exit $?"
printf "good\n" > src/work.txt
git add src/work.txt
agstd hook pre-commit
echo "exit $?"
