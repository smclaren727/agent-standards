source "$FIXTURE_PACK/tools/lib.sh"
fx_init
fx_starter
git add -A
fx_commit root 2026-12-01T09:00:00+00:00 'chore: adopt agstd'
fx_change x; fx_commit c1 2026-12-02T09:00:00+00:00 'feat: x'
s=$(git rev-parse --short=7 HEAD)
mkdir -p docs/changelog
printf '# Changelog: 2026-11\n\nHand-made month that must not be touched.\n' > docs/changelog/2026-11.md
printf 'old text\n' > docs/changelog/2026-12.md
git add -A
fx_commit refresh 2027-01-02T00:00:00+00:00 'docs: refresh changelog'
