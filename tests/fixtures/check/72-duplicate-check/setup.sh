source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[[checks]]
name = "fmt"
group = "static"
kind = "check"
cmd = ["true"]

[[checks]]
name = "fmt"
group = "full"
kind = "check"
cmd = ["true"]
TOML
git add -A
