result=$(agstd hook pre-commit)
status=$?
case $(uname -s) in Darwin) slots="$HOME/Library/Caches/agstd/slots" ;; *) slots="$HOME/.cache/agstd/slots" ;; esac
key=$(python3 -c 'import hashlib, os; print(hashlib.sha256(os.getcwdb()).hexdigest()[:16])')
printf '%s\n' "$result" | sed "s|$slots/$key: unavailable; offline; .*|SLOT: unavailable; offline; ...|"
exit "$status"
