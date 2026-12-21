show() {
  agstd "$@" >../out 2>../err; code=$?
  echo "\$ agstd $*"
  echo "exit $code"
  sed 's/^/out: /' ../out
  sed 's/^/err: /' ../err
}
show check
show check --staged
rm -f ../out ../err
