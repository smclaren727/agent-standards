source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[paths]
size_exempt = ["vendor/**"]

[modules.arch_map]
enabled = false
reason = "Fixture."
source = "https://example.invalid/decision"
date = "2026-12-02"

[[exceptions]]
rule = "paths.size_exempt"
scope = "vendor/**"
date = "2026-12-01"
source = "https://example.invalid/decision"
instead = "Vendored code is replaced, not edited."

[[checks]]
name = "tests"
group = "full"
kind = "suite"
cmd = ["true"]
TOML
fx_rules comments-workflow_lane.md
printf -- '- item\n' > TODO.md
git add -A
git rm -q .githooks/pre-merge-commit ROADMAP.md
