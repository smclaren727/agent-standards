# A real saved result of a range that moves the pin from v0.1.0 to v0.2.0.
agstd verify "$1" --out ../result.json >/dev/null 2>&1; echo "verify exit $?"
grep -q '"lane@v0.1.0"' ../result.json && echo "saved lane@v0.1.0"
mkdir ../plain
check() {
  agstd verify --check-result ../result.json "$1" 2>&1; echo "checkout exit $?"
  (cd ../plain && agstd verify --check-result ../result.json --offline 2>&1; echo "offline exit $?")
}
# rewrite every prompts_used entry of the lane prompt and recompute the digest
rewrite() {
  python3 -I - "$FIXTURE_PACK/tools" ../result.json "$1" <<'EOS'
import json, sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[1])
import mkresult
result = json.load(open(sys.argv[2]))
for holder in (result, result["test_first_evidence"]):
    assert len(holder["prompts_used"]) == 1
    holder["prompts_used"] = ["lane@" + sys.argv[3]]
result["result_digest"] = mkresult.digest(result)
json.dump(result, open(sys.argv[2], "w"))
EOS
}
# control: the same version, rewritten the same way, is still accepted
rewrite v0.1.0
echo "# v0.1.0"
check "$1"
rewrite v0.0.9
echo "# v0.0.9"
check "$1"
rm ../result.json
rmdir ../plain
