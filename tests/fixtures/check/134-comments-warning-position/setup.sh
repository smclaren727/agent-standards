source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'x\n' > TODO.md
printf '\n[[checks]]\nname = "t"\ngroup = "full"\nkind = "suite"\ncmd = ["true"]\n' >> agstd.toml
git rm -q ROADMAP.md
git add -A
