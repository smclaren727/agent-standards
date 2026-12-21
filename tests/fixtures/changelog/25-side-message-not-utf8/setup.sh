source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
parent=$(git rev-parse HEAD)
GIT_INDEX_FILE=../t.idx git read-tree HEAD
blob=$(printf 's\n' | git hash-object -w --stdin)
GIT_INDEX_FILE=../t.idx git update-index --add --cacheinfo 100644,$blob,s.txt
tree=$(GIT_INDEX_FILE=../t.idx git write-tree)
rm ../t.idx
side=$({
  printf 'tree %s\nparent %s\n' "$tree" "$parent"
  printf 'author Fixture Author <author@example.invalid> %s +0000\n' 1796202000
  printf 'committer Fixture Committer <committer@example.invalid> %s +0000\n' 1796202000
  printf '\nfeat: side\n\nbody \377\n'
} | git hash-object -t commit -w --literally --stdin)
git branch side "$side"
if [ "$(git cat-file commit "$side" | LC_ALL=C grep -a -c "$(printf '\377')")" != 1 ]; then
  echo "side commit does not hold byte 0xff" >&2; exit 1
fi
fx_merge m 2026-12-03T09:00:00+00:00 'feat!: merge' side
