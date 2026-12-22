source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf '\n[[checks]]\nname = "lint"\ngroup = "static"\nkind = "check"\ncmd = ["true"]\n' >> agstd.toml
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
printf 'enforces = ["comments"]\n\n[paths]\ntest_reads = ["GLOSSARY.md"]\n' >> agstd.toml
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
