source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_host
fx_docs_repo fail
cat >> agstd.toml <<EOT

[[checks]]
name = "far"
group = "static"
kind = "check"
cmd = ["sh", "scripts/lint.sh"]
host = "$OTHER_HOST"
EOT
fx_docs_base
printf '# Note\n' > NOTE.md
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'docs: note'
cp "$FIXTURE_CASE/run.sh" ../run.sh
