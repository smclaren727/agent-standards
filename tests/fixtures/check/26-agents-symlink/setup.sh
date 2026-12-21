source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mv AGENTS.md AGENTS-real.md
ln -s AGENTS-real.md AGENTS.md
git add -A
