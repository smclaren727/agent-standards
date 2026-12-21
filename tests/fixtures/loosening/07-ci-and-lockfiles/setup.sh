source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p .github/workflows
printf 'on: push\n' > .github/workflows/ci.yml
printf '# lock\n' > Cargo.lock
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
printf 'on: [push]\n' > .github/workflows/ci.yml
printf '# lock 2\n' > Cargo.lock
mkdir -p web
printf '{}\n' > web/package-lock.json
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
