source "$FIXTURE_PACK/tools/lib.sh"
fx_init
printf '# Ours\n' > AGENTS.md
mkdir .githooks
cp "$FIXTURE_PACK/starter/tree/.githooks/pre-commit" .githooks/pre-commit
chmod 644 .githooks/pre-commit
