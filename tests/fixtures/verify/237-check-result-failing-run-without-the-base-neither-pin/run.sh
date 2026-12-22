# agstd's own saved result, unedited, checked where the base commit is and where it is not
agstd verify "$1" --prompt-rev lane@v0.0.9 --out ../result.json >/dev/null 2>&1; echo "verify exit $?"
python3 -I -c 'import json; r = json.load(open("../result.json")); print("status", r["status"], "loosening", "null" if r["loosening"] is None else "present", "prompts", *r["prompts_used"])'
mkdir ../plain
agstd verify --check-result ../result.json "$1" 2>&1; echo "checkout exit $?"
(cd ../plain && agstd verify --check-result ../result.json --offline 2>&1; echo "offline exit $?")
# two repositories without the base commit: a shallow clone, and a new adopted one
git clone -q --depth 1 "file://$PWD" ../shallow
git init -q -b main ../fresh
(cd ../fresh && agstd init --no-activate >/dev/null && git add -A && git -c user.name=a -c user.email=a@b.invalid commit -q --no-verify -m 'chore: adopt agstd')
for other in shallow fresh; do
  (
    cd "../$other" || exit 9
    git cat-file -e "$1^{commit}" 2>/dev/null || echo "$other lacks the base"
    agstd verify --check-result ../result.json "$1" 2>&1; echo "$other exit $?"
  )
done
rm -rf ../shallow ../fresh
rm ../result.json
rmdir ../plain
# the suite's marker, outside the repository
rm -f ../ran
