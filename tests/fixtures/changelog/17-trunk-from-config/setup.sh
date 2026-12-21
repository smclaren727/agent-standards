source "$FIXTURE_PACK/tools/lib.sh"
fx_init
fx_starter
sed -i.bak 's/trunk = "main"/trunk = "develop"/' agstd.toml && rm agstd.toml.bak
git checkout -q -b develop
git add -A
fx_commit root 2026-12-01T09:00:00+00:00 'chore: adopt agstd'
fx_change x
fx_commit c1 2026-12-02T09:00:00+00:00 'feat: x'
