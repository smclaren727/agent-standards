source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/docsrange.sh"
fx_host
fx_docs_repo fail
mkdir -p scripts
fx_script scripts/setup.sh <<'EOS'
echo ran > "$FIXTURE_ROOT/setup-ran"
mkdir -p deps
EOS
cat >> agstd.toml <<EOT
needs = ["deps"]

[[checks]]
name = "other"
group = "full"
kind = "check"
cmd = ["sh", "scripts/suite.sh"]
host = "$OTHER_HOST"

[[setup]]
name = "deps"
inputs = ["scripts/**"]
outputs = ["deps"]
cmds = [["sh", "scripts/setup.sh"]]
EOT
fx_docs_base
printf -- '- later\n' >> BACKLOG.md
git add -A
fx_commit c1 2026-12-03T09:00:00+00:00 'docs: backlog'
cp "$FIXTURE_CASE/run.sh" ../run.sh
