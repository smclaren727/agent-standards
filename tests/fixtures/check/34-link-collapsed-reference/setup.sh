source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > AGENTS.md <<'MD'
# AGENTS.md

See [docs/agstd.md][].

[docs/agstd.md]: docs/agstd.md
MD
git add -A
