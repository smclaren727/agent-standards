source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > AGENTS.md <<'MD'
# AGENTS.md

See [the rules](./docs/agstd.md#core "Rules").
MD
git add -A
