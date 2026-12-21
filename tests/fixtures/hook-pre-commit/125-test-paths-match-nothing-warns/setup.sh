source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[[checks]]
name = "tests"
group = "full"
kind = "suite"
cmd = ["true"]

[[checks]]
name = "lint"
group = "static"
kind = "check"
cmd = ["true"]
TOML
mkdir -p Tests
printf 'test\n' > Tests/AppTests.swift
git add -A
