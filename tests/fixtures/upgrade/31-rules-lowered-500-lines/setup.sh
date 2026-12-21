source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat >> agstd.toml <<'TOML'

[limits]
max_file_lines = 500
TOML
printf '# old\n' > docs/agstd.md
