show() { "$@" 2>&1; echo "exit $?"; }
show agstd check
show agstd check --staged
mkdir -p .githooks
cp -p "$FIXTURE_PACK/starter/tree/.githooks/pre-merge-commit" .githooks/
show agstd check
show agstd check --staged
rm .githooks/pre-merge-commit
