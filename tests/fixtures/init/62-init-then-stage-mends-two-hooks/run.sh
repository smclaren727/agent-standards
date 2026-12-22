show() { "$@" 2>&1; echo "exit $?"; }
show agstd check --staged
agstd init --no-activate >/dev/null; echo "init exit $?"
show agstd check --staged
git add .githooks/pre-merge-commit
show agstd check --staged
