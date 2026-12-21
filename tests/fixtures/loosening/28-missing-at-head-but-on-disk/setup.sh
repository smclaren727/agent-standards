source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git rm -q --cached .agstd-version
fx_commit - 2026-12-02T09:00:00+00:00 'chore: drop a file'
fx_init ../noconfig
(cd ../noconfig && fx_starter && git add -A && git rm -q --cached agstd.toml && fx_commit - 2026-12-02T09:00:00+00:00 'chore: no config')
cp "$FIXTURE_CASE/run.sh" ../run.sh
