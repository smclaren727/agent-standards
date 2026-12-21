source "$FIXTURE_PACK/tools/lib.sh"
fx_init
fx_starter
git add -A
fx_commit root 2026-12-01T00:00:00+00:00 'chore: adopt agstd'
for i in $(seq 1 820); do
  d=$(date -u -j -v+${i}M -f '%Y-%m-%dT%H:%M:%S' 2026-12-01T00:00:00 '+%Y-%m-%dT%H:%M:%S+00:00' 2>/dev/null || date -u -d "2026-12-01T00:00:00Z + $i minutes" '+%Y-%m-%dT%H:%M:%S+00:00')
  fx_commit n$i "$d" "fix: change $i"
done
