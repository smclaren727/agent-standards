source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[modules]
comments = true
arch_map = true
workflow_lane = true
model_verify = false

[limits]
max_file_lines = 800
max_agents_bytes = 8192
max_arch_lines = 200

[paths]
test_paths = ["tests/**", "**/*_test.py"]
tool_configs = [".config/lint.yaml"]
rule_docs = ["docs/conventions.md"]
golden_paths = ["tests/golden/**"]

[[checks]]
name = "fmt"
group = "static"
kind = "check"
cmd = ["cargo", "fmt", "--check"]

[[checks]]
name = "tests"
group = "full"
kind = "suite"
cmd = ["cargo", "test"]
dir = "."
host = "macos-arm64"
timeout_secs = 900

[[checks]]
name = "e2e"
group = "full"
kind = "acceptance"
cmd = ["./scripts/e2e.sh"]
workflow = "Run the CLI against a sample repo."
outside_inputs = ["network"]
TOML
git add -A
