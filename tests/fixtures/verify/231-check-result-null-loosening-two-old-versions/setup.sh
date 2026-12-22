source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_docs_repo pass
cp agstd.toml ../agstd.toml.good
printf 'trunk = \n' > agstd.toml
printf 'v0.1.0\n' > .agstd-version
fx_docs_base
cp ../agstd.toml.good agstd.toml
rm ../agstd.toml.good
printf 'v0.2.0\n' > .agstd-version
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'fix: repair the config and move the pin'
cp "$FIXTURE_CASE/run.sh" ../run.sh
