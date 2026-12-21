show() {
  agstd "$@" >../out 2>../err; code=$?
  echo "\$ agstd $*"
  echo "exit $code"
  sed 's/^/out: /' ../out
  sed 's/^/err: /' ../err
}
state() {
  rm -rf .agstd-version .AGSTD-VERSION
  echo "# $1"
}
both() {
  show check --staged
  show hook commit-msg ../msg
}
state file; cp -p ../pin.bak .agstd-version; both
state symlink; ln -s ../pin.bak .agstd-version; both
state 'dangling symlink'; ln -s nowhere .agstd-version; both
state directory; mkdir .agstd-version; both
state fifo; mkfifo .agstd-version; both
state absent; both
state 'other case'; cp -p ../pin.bak .AGSTD-VERSION; both
rm -rf .AGSTD-VERSION
cp -p ../pin.bak .agstd-version
rm -f ../out ../err
