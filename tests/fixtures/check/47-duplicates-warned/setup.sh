source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf '# Todo\n\nSee [backlog](BACKLOG.md).\n' > TODO.md
printf 'stuff\n' > concepts.md
printf 'a\nb\nc\nd\ne\n[x](ROADMAP.md)\n' > CHANGELOG.md
mkdir -p docs && printf 'stuff\n' > docs/TODO.md
git add -A
