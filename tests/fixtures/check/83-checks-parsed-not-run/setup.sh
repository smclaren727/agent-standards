source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[[checks]]
name = "touch"
group = "static"
kind = "check"
cmd = ["sh", "-c", "touch ran"]
TOML
git add -A
