source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[paths]
cache_dirs = ["installed/cache"]

[[setup]]
name = "deps"
cmds = [["sh", "-c", "mkdir installed && touch installed/file"]]
inputs = ["agstd.toml"]
outputs = ["installed"]

[[checks]]
name = "consume"
group = "static"
kind = "check"
cmd = ["sh", "-c", "mkdir -p installed/cache && touch installed/cache/data installed/tmp && rm installed/tmp && touch -t 203701010000 installed"]
needs = ["deps"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
TOML
git add agstd.toml
cp "$FIXTURE_CASE/run.sh" ../run.sh
