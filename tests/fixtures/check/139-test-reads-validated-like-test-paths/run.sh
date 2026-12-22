cp agstd.toml ../base.toml
try() { cp ../base.toml agstd.toml; printf '\n[paths]\n%s = %s\n' "$1" "$2" >> agstd.toml; agstd check 2>&1; echo "exit $?"; }
for value in '"x"' '[1]' '["/x/**"]' '["{a,b}.md"]'; do
  a=$(try test_paths "$value")
  b=$(try test_reads "$value" | sed 's/test_reads/test_paths/g')
  if [ "$a" = "$b" ]; then echo "$value same"; else echo "$value differs: $b"; fi
done
try test_reads '["/x/**"]'
try test_reads '["GLOSSARY.md", "src/docs/**"]'
cp ../base.toml agstd.toml
rm ../base.toml
