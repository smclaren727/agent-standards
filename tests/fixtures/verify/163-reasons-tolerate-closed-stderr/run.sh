agstd verify "$1" 2>&- >../out.json
[ "$?" -eq 1 ] && grep -q '^  "status": "fail"' ../out.json || exit 1
python3 - "$1" >../out.json <<'PYTHON'
import os
import sys

reader, writer = os.pipe()
os.close(reader)
os.dup2(writer, 2)
os.execvp("agstd", ["agstd", "verify", sys.argv[1]])
PYTHON
printf 'exit %s\n' "$?"
grep -c '^  "status": "fail"' ../out.json || :
