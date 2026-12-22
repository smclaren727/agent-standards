source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf '\n[[checks]]\nname = "lint"\ngroup = "static"\nkind = "check"\ncmd = ["true"]\nenforces = %s\n' '[1]' >> agstd.toml
