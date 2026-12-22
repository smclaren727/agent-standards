# a real passing result with loosening null, then two versions neither of which is the candidate pin
agstd verify "$1" --prompt-rev lane@v0.1.0 --out ../result.json >/dev/null 2>&1; echo "verify exit $?"
python3 -I - "$FIXTURE_PACK/tools" ../result.json <<'EOS'
import json, sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[1])
import mkresult
r = json.load(open(sys.argv[2]))
print("status", r["status"], "loosening", json.dumps(r["loosening"]))
r["prompts_used"] = ["brief-tester@v0.0.9", "lane@v0.1.0"]
r["result_digest"] = mkresult.digest(r)
json.dump(r, open(sys.argv[2], "w"))
EOS
mkdir ../plain
(cd ../plain && agstd verify --check-result ../result.json --offline 2>&1; echo "offline exit $?")
rm ../result.json
rmdir ../plain
rm -f ../ran
