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

[paths]
test_paths = ["Tests/**", "unit/**"]
golden_paths = ["AGENTS.md"]
TOML
mkdir -p Tests
printf 'test\n' > Tests/AppTests.swift
git add -A
rm Tests/AppTests.swift
mkdir unit && printf 'test\n' > unit/untracked.txt
cp "$FIXTURE_CASE/run.sh" ../run.sh
