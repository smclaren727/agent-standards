source "$FIXTURE_PACK/tools/lib.sh"
fx_init
fx_starter
git add -A
fx_commit root 2026-12-01T09:00:00+00:00 'chore: adopt agstd'
fx_change x; fx_commit c1 2026-12-02T09:00:00+00:00 'feat: x'
s=$(git rev-parse --short=7 HEAD)
mkdir -p docs/changelog
printf '# Changelog: 2026-11\n\nHand-made month that must not be touched.\n' > docs/changelog/2026-11.md
blob=$(printf 'x\n' | git hash-object -w --stdin)
GIT_INDEX_FILE=../t.idx git update-index --add --cacheinfo 100644,$blob,docs/changelog/2026-12.md
tree=$(GIT_INDEX_FILE=../t.idx git write-tree)
rm ../t.idx
c=$(GIT_AUTHOR_DATE=2026-12-03T00:00:00+00:00 GIT_COMMITTER_DATE=2026-12-03T00:00:00+00:00 git commit-tree "$tree" -m 'docs: refresh changelog')
git branch refresh-only "$c"
