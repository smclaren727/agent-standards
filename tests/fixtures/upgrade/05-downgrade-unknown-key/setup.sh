source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'v0.3.0\n' > .agstd-version
printf '\n[future]\nx = 1\n' >> agstd.toml
