source "$FIXTURE_PACK/tools/lib.sh"
fx_init
fx_starter
sed -i.bak 's/trunk = "main"/trunk = "main~1"/' agstd.toml && rm agstd.toml.bak
git add -A
fx_commit root 2026-12-01T09:00:00+00:00 'chore: adopt agstd'
fx_change x; fx_commit c1 2026-12-02T09:00:00+00:00 'feat: x'
fx_change y; fx_commit c2 2026-12-03T09:00:00+00:00 'feat: y'
