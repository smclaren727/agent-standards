source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf '\n[[exceptions]]\nrule = "verify.documentation_only"\nscope = "**"\ndate = "2026-12-02"\nsource = "https://example.invalid/d"\ninstead = "x"\n' >> agstd.toml
