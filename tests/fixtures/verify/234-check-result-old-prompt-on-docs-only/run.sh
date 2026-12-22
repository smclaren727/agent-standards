# a real passing result with an old prompt; its digest is recomputed for the control and after the edit
agstd verify "$1" --prompt-rev lane@v0.1.0 --out ../result.json >/dev/null 2>&1; echo "verify exit $?"
python3 -I -c 'import json; r = json.load(open("../result.json")); print("status", r["status"], r["coverage_claim"], "loosening", json.dumps(r["loosening"]), "prompts", *r["prompts_used"])'
mkdir ../plain
check() {
  python3 -I - "$FIXTURE_PACK/tools" ../result.json "$1" <<'EOS'
import json, sys
sys.dont_write_bytecode = True
sys.path.insert(0, sys.argv[1])
import mkresult
r = json.load(open(sys.argv[2]))
if sys.argv[3] == "edited":
    candidate = r["candidate"]
    r["coverage_claim"] = "docs_only"
    for check in r["checks"]:
        if check["group"] == "full":
            check.update(status="skipped", skip_reason="docs_only", duration_ms=0, exit_code=None,
                         confinement=None, suite_report=None, error=None)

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
# the suite's marker, outside the repository
rm -f ../ran
