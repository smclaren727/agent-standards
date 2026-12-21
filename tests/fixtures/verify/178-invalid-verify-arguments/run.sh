show() {
  agstd "$@" >../out 2>../err; code=$?
  echo "\$ agstd $*"
  echo "exit $code"
  sed 's/^/out: /' ../out
  sed 's/^/err: /' ../err
}
show verify
show verify --help extra
show verify --root --help
rm -f ../out ../err
