show() {
  agstd "$@" >../out 2>../err; code=$?
  echo "\$ agstd $*"
  echo "exit $code"
  sed 's/^/out: /' ../out
  sed 's/^/err: /' ../err
}
show check
show check --staged
# the unstaged-paths note is not this case's subject
show hook pre-commit | grep -v '^out: note: '
cd src
sub() {
  agstd "$@" >../../out 2>../../err; code=$?
  echo "\$ agstd $*"
  echo "exit $code"
  sed 's/^/out: /' ../../out
  sed 's/^/err: /' ../../err
}
sub check
cd ..
rm -f ../out ../err
