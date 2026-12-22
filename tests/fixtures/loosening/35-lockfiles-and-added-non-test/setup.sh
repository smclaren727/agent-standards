source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts
printf 'a = 1\n' > Cargo.lock
printf 'x\0y\n' > bun.lockb
printf '\n[[checks]]\nname = "s"\ngroup = "static"\nkind = "check"\ncmd = ["sh", "scripts/check.sh"]\n' >> agstd.toml
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
printf 'a = 2\nb = 3\n' > Cargo.lock
printf 'x\0z\n' > bun.lockb
printf 'exit 0\n# more\n' > scripts/check.sh
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
fx_record base base
