source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p src
printf 'a\n' > src/a.rs
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
printf 'b\n' > src/a.rs
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
