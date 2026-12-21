export PIDFILE="$(cd .. && pwd)/pid" HANGFLAG="$(cd .. && pwd)/hang"
agstd hook pre-commit
echo "exit $?"
