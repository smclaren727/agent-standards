# A real saved result of a range that moves the pin from v0.1.0 to v0.2.0.
agstd verify "$1" --out ../result.json >/dev/null 2>&1; echo "verify exit $?"
grep -q '"lane@v0.1.0"' ../result.json && echo "saved lane@v0.1.0"
mkdir ../plain
check() {
  agstd verify --check-result ../result.json "$1" 2>&1; echo "checkout exit $?"
  (cd ../plain && agstd verify --check-result ../result.json --offline 2>&1; echo "offline exit $?")
}
check "$1"
rm ../result.json
rmdir ../plain
