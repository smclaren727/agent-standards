agstd hook pre-commit
echo "exit $?"
agstd hook pre-commit
echo "exit $?"
echo PARENT
git status --porcelain
git for-each-ref --format='%(refname)'
git config --get hook.evil.command || echo no-hook-config
git config --get core.hooksPath || echo no-hooks-path
git diff --quiet AGENTS.md && echo agents-clean
test -e stray-file || echo no-stray-file
