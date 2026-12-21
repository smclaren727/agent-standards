rows="$(cd .. && pwd)/rows"
base=$(git rev-parse HEAD)
work="$TMPDIR/work"
trap 'rm -rf "$work"' EXIT
git clone -q . "$work"
cd "$work"
git config maintenance.auto false
for n in $(cat "$rows/list"); do
  git reset -q --hard "$base"
  git commit -q --allow-empty --allow-empty-message --cleanup=verbatim -F "$rows/$n.msg"
  agstd verify "$base" > /dev/null 2>&1
  echo "$n $?"
done
