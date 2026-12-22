agstd verify "$1" > ../result.json; echo "exit $?"
id=$(agstd --version)
python3 - "$id" <<'EOF'
import json, re, sys
r = json.load(open("../result.json"))
m = re.fullmatch(r"agstd v0\.2\.0 \((.+)\)", sys.argv[1])
print("agstd_version", r.get("agstd_version"))
print("build equals --version", bool(m) and r.get("agstd_build") == m.group(1))
EOF
rm ../result.json
