result=$(agstd hook pre-commit)
status=$?
case $(uname -s) in Darwin) slots="$HOME/Library/Caches/agstd/slots" ;; *) slots="$HOME/.cache/agstd/slots" ;; esac
key=$(python3 -c 'import hashlib, os; print(hashlib.sha256(os.getcwdb()).hexdigest()[:16])')
printf '%s\n' "$result" | python3 -c '
import sys
expected = sys.argv[1] + ": bad   end" + "0" * 488 + "…"
print(sys.stdin.read().replace(expected, "SLOT: bounded"), end="")
' "$slots/$key"
exit "$status"
