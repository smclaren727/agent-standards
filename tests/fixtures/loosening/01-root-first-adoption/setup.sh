source "$FIXTURE_PACK/tools/lib.sh"
fx_init
fx_starter
mkdir -p src tests
printf 'fn main() {}\n' > src/main.rs
printf '#[test]\nfn a() {}\n' > tests/a_test.rs
git add -A
fx_commit head 2026-12-02T09:00:00+00:00 'feat: adopt agstd'
