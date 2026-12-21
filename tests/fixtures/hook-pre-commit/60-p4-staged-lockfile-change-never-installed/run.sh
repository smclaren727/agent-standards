agstd hook pre-commit
echo "exit $?"
printf "2\n" > lock.txt
git add lock.txt
agstd hook pre-commit
echo "exit $?"
echo "parent lock: $(cat installed/lock.txt)"
