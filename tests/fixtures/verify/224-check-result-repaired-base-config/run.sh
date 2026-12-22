# agstd's own saved result, checked against the checkout and offline
agstd verify "$1" --prompt-rev lane@v0.1.0 --out ../result.json >/dev/null 2>&1; echo "verify exit $?"
python3 -I -c 'import json; r = json.load(open("../result.json")); print("status", r["status"], "loosening", json.dumps(r["loosening"]), "prompts", r["prompts_used"][0])'
mkdir ../plain
agstd verify --check-result ../result.json "$1" 2>&1; echo "checkout exit $?"
(cd ../plain && agstd verify --check-result ../result.json --offline 2>&1; echo "offline exit $?")
rm ../result.json
rmdir ../plain
# the suite's marker, outside the repository
rm -f ../ran
