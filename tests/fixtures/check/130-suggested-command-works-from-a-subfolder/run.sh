cd sub
line=$(agstd check | grep '^fail: AGENTS.md')
echo "$line"
eval "${line#*; run }"
git ls-files --full-name :/ | grep 'AGENTS.md$'
agstd check | tail -1
