source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
fx_lines 900 sub/dir/Cargo.lock
fx_lines 900 go.sum
fx_lines 900 web/pnpm-lock.yaml
fx_lines 900 Cargo.lock.bak
git add -A
