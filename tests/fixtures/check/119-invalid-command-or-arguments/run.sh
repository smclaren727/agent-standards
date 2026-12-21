show() {
  agstd "$@" >../out 2>../err; code=$?
  echo "\$ agstd $*"
  echo "exit $code"
  sed 's/^/out: /' ../out
  sed 's/^/err: /' ../err
}
show 
show bogus
show check --bogus
show check --help extra
show check --staged --help
show init --help extra
show upgrade -h extra
show hook --help extra
show hook pre-commit --help
show hook commit-msg --help
show help check
show --help extra
show -h extra
agstd check "$(printf 'bad\377')" >../out 2>../err; echo "non-UTF-8 argument: exit $?"
sed 's/^/out: /' ../out
sed 's/^/err: /' ../err
rm -f ../out ../err
