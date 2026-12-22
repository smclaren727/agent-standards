# agstd's own saved result, checked against the checkout and offline
agstd verify "$1" --out ../result.json >/dev/null 2>&1; echo "verify exit $?"
python3 -I -c 'import json; r = json.load(open("../result.json")); print("status", r["status"], "loosening", json.dumps(r["loosening"]), "prompts", *r["prompts_used"])'
mkdir ../plain
agstd verify --check-result ../result.json "$1" 2>&1; echo "checkout exit $?"
(cd ../plain && agstd verify --check-result ../result.json --offline 2>&1; echo "offline exit $?")
rm ../result.json
rmdir ../plain
