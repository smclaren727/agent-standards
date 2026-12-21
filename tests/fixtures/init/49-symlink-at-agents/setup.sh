source "$FIXTURE_PACK/tools/lib.sh"
fx_init
printf 'x\n' > other.md
ln -s other.md AGENTS.md
