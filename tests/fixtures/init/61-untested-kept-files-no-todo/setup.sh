source "$FIXTURE_PACK/tools/lib.sh"
fx_init
mkdir docs
printf '[[[ not toml\n' > agstd.toml
printf 'v0.0.9\n' > .agstd-version
printf 'other rules\n' > docs/agstd.md
printf '# A\n\n[rules](docs/agstd.md)\n' > AGENTS.md
fx_pad AGENTS.md 9000
