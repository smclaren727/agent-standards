# a real documentation-only result; its digest is recomputed after every edit
agstd verify "$1" --out ../result.json >/dev/null 2>&1; echo "verify exit $?"
python3 -I -c 'import json; r = json.load(open("../result.json")); print(r["coverage_claim"], *(i["path"] for i in r["loosening"]["items"]))'
mkdir ../plain
check() {
  python3 -I - "$FIXTURE_PACK/tools" ../result.json "$1" <<'EOS'
import json, sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[1])
import mkresult
r = json.load(open(sys.argv[2]))
if sys.argv[3] == "edited":
    candidate, loosening = r["candidate"], r["loosening"]

    def item(category, path, change, effect, summary, added, removed, old_path=None):
        loosening["items"].append(dict(category=category, path=path, old_path=old_path, change=change,
                                       effect=effect, summary=summary, added=added, removed=removed))
        loosening["items"].sort(key=lambda i: (i["category"], i["path"], i["change"]))

    candidate["kind"] = "root_commit"
    candidate["base_sha"] = candidate["merge_base_sha"] = candidate["base_is_ancestor"] = None
    loosening.update(base=None, previous_config="absent", items=[])

r["result_digest"] = mkresult.digest(r)
json.dump(r, open("../plain/" + sys.argv[3] + ".json", "w"))
EOS
  (cd ../plain && agstd verify --check-result "$1.json" --offline 2>&1; echo "offline exit $?")
  rm "../plain/$1.json"
}
echo "# unedited"
check control
echo "# edited"
check edited
rm ../result.json
rmdir ../plain
