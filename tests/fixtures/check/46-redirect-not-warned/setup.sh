source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf 'See [the backlog](BACKLOG.md).\n' > TODO.md
printf 'Moved to [the changelog](./docs/changelog/).\n' > CHANGELOG.md
git add -A
