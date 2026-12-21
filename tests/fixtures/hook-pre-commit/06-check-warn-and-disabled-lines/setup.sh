source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[modules.arch_map]
enabled = false
reason = "Fixture."
source = "https://example.invalid/decision"
date = "2026-12-02"
EOT
fx_rules comments-workflow_lane.md
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
printf -- '- item\n' > TODO.md
git add TODO.md
