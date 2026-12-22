agstd upgrade; echo "exit $?"
agstd init --no-activate >/dev/null; echo "init exit $?"
git add -A
agstd check --staged; echo "exit $?"
