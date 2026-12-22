source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p tests golden
printf '\n[paths]\ngolden_paths = ["golden/**"]\n' >> agstd.toml
printf 'run\n' > tests/mode.sh
printf 'a\0b\n' > tests/blob.bin
printf 'c\0d\n' > tests/dead.bin
printf 'gold one\ngold two\n' > golden/a
printf '#!/bin/sh\nexit 0\n' > .githooks/pre-push
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
: > tests/empty.rs
chmod 755 tests/mode.sh
printf 'a\0c\n' > tests/blob.bin
git rm -q tests/dead.bin
git mv golden/a golden/b
git mv .githooks/pre-push .githooks/post-merge
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
