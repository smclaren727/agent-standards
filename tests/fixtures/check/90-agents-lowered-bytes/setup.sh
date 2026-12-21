source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[limits]
max_agents_bytes = 4096
TOML
sed 's/8,192 bytes/4,096 bytes/' docs/agstd.md > d.tmp && mv d.tmp docs/agstd.md
fx_pad AGENTS.md 4097
git add -A
