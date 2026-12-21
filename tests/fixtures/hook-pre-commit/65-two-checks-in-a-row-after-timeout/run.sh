export PIDFILE="$(cd .. && pwd)/pid" HANGFLAG="$(cd .. && pwd)/hang"
touch "$HANGFLAG"
agstd hook pre-commit
echo "exit $?"
rm "$HANGFLAG"
agstd hook pre-commit
echo "exit $?"
