agstd verify "$1" --out ../out.json
echo "exit $?"
python3 -c 'import json; r=json.load(open("../out.json")); print(r["status"], r["coverage_claim"])'
rm ../out.json
