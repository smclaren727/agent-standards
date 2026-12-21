source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf '\n[modules.arch_map]\nenabled = false\nsource = "https://example.invalid/x"\ndate = "2026-12-01"\n' >> agstd.toml
git add -A
