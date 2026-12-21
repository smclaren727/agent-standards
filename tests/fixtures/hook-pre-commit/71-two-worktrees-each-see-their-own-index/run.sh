agstd hook pre-commit
echo "exit $?"
(cd ../wt && agstd hook pre-commit; echo "exit $?")
