source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'v0.0.9\n' > .agstd-version
printf '# old rules\n' > docs/agstd.md
printf '\n[modules]\nmodel_verify = true\n' >> agstd.toml
