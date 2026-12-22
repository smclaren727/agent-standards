source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p tests
awk 'BEGIN{for(i=1;i<=5;i++) printf "gone %d\n", i}' > tests/gone.rs
awk 'BEGIN{for(i=1;i<=9;i++) printf "moved %d\n", i}' > tests/before.rs
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
git rm -q tests/gone.rs
git mv tests/before.rs tests/after.rs
sed 's/^moved 9$/moved nine/' tests/after.rs > ../t && cat ../t > tests/after.rs && rm ../t
printf 'a\0b\n' > tests/data.bin
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
fx_record base base
