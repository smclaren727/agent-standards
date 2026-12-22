source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p tests
awk 'BEGIN{for(i=1;i<=30;i++) printf "old %d\n", i}' > tests/old.rs
awk 'BEGIN{for(i=1;i<=8;i++) printf "kept %d\n", i}' > tests/a.rs
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
awk 'BEGIN{for(i=1;i<=30;i++) { if (i>=10 && i<=12) { if (i==10) for(j=1;j<=12;j++) printf "new %d\n", j } else printf "old %d\n", i }}' > tests/old.rs
awk 'BEGIN{for(i=1;i<=210;i++) printf "added %d\n", i}' > tests/new.rs
git mv tests/a.rs tests/b.rs
sed 's/^set -eu$/set -e/' .githooks/pre-commit > ../h && cat ../h > .githooks/pre-commit && rm ../h
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
fx_record base base
