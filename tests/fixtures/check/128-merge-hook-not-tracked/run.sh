show() {
  agstd "$@" >../out 2>../err; code=$?
  echo "\$ agstd $*"
  echo "exit $code"
  sed 's/^/out: /' ../out
  sed 's/^/err: /' ../err
}
h=.githooks/pre-merge-commit
state() {
  rm -rf $h
  echo "# $1"
}
all() {
  show check
  show check --staged
  show hook pre-commit
}
state file; cp -p ../hook.bak $h; all
state symlink; ln -s ../../hook.bak $h; all
state directory; mkdir $h; all
state absent; all
cp -p ../hook.bak $h
rm -f ../out ../err
