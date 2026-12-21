source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > AGENTS.md <<'MD'
# AGENTS.md

Use `[rules](docs/agstd.md)` as the link.
MD
git add -A
