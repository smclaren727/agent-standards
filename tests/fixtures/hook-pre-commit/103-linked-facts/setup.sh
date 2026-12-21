source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat >> agstd.toml <<'TOML'

[[checks]]
name = "quiet"
group = "static"
kind = "check"
cmd = ["sh", "-c", "true"]
TOML
git add agstd.toml
