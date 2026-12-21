source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
fx_pad AGENTS.md 8000
printf '\000' >> AGENTS.md
fx_pad AGENTS.md 8300
git add -A
