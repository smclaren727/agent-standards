agstd hook pre-commit
echo "exit $?"
echo edited > installed/dep.txt
agstd hook pre-commit
echo "exit $?"
cat installed/dep.txt
