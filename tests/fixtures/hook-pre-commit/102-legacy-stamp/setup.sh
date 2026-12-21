source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'good\n' > sample
cat >> agstd.toml <<'EOT'

[[setup]]
cmds = [["mkdir", "installed"], ["cp", "sample", "installed/sample"]]
inputs = ["sample"]
name = "deps"
outputs = ["installed"]

[[checks]]
name = "show"
group = "static"
kind = "check"
cmd = ["cmp", "sample", "installed/sample"]
needs = ["deps"]
EOT
git add -A
cp "$FIXTURE_CASE/run.sh" ../run.sh
