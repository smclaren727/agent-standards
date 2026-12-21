source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git checkout -q -b side
printf 's1\n' > s1.txt; git add -A
fx_commit s1 2026-12-02T09:00:00+00:00 'feat: side one'
printf 's2\n' > s2.txt; git add -A
fx_commit s2 2026-12-02T10:00:00+00:00 'feat: side two'
git checkout -q main
fx_merge m 2026-12-03T09:00:00+00:00 'feat!: merge' side
id=$(git rev-parse side~1)
rm -f ".git/objects/${id:0:2}/${id:2}"
if git cat-file -e "$id" 2>/dev/null; then echo "object still present (packed?)" >&2; exit 1; fi
