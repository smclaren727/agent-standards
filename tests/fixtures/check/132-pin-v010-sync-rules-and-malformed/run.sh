printf 'v0.1.0\n' > .agstd-version
agstd upgrade --sync-rules 2>&1; echo "exit $?"
printf 'v0.1\n' > .agstd-version
agstd check 2>&1; echo "exit $?"
printf 'v0.2.0\n' > .agstd-version
