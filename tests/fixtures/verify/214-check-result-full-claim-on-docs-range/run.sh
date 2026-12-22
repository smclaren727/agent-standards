cd ../clone2
agstd verify --check-result ../result.json "$1" 2>&1; echo "checkout exit $?"
agstd verify --check-result ../result.json --offline 2>&1; echo "offline exit $?"
