show() {
  agstd "$@" >../out 2>../err; code=$?
  echo "\$ agstd $*"
  echo "exit $code"
  sed 's/^/out: /' ../out
  sed 's/^/err: /' ../err
}
cp agstd.toml ../agstd.toml.bak
variant() {
  cp ../agstd.toml.bak agstd.toml
  echo "# $1"
  printf '\n[paths]\ntest_paths = %s\n' "$1" >> agstd.toml
  show check
}
variant '["Tests/**"]'
variant '[]'
variant '["nothing/**", "Tests/**"]'
echo "# no suite check"
sed 's/kind = "suite"/kind = "acceptance"/' ../agstd.toml.bak > agstd.toml
printf 'workflow = "Run it."\n' >> agstd.toml
show check
echo "# no checks"
sed '/^\[\[checks\]\]/,$d' ../agstd.toml.bak > agstd.toml
show check
cp ../agstd.toml.bak agstd.toml
rm ../agstd.toml.bak
rm -f ../out ../err
