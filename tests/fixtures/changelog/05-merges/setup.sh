source "$FIXTURE_PACK/tools/lib.sh"
fx_init
fx_starter
git add -A
fx_commit root 2026-12-01T09:00:00+00:00 'chore: adopt agstd'
mkdir -p docs/specs
printf '# A\n' > docs/specs/2026-12-01-a.md
git add -A
fx_commit c_speca 2026-12-01T12:00:00+00:00 'docs: add spec a'
git checkout -q -b f1
fx_change f1; fx_commit s_f1 2026-12-02T09:00:00+00:00 'feat(api): add endpoint'
git checkout -q main
fx_merge m_hosted 2026-12-02T10:00:00+00:00 "$(printf 'Merge pull request #12 from org/f1\n\nfeat(api): add endpoint')" f1
git checkout -q -b f2
mkdir -p cfg; printf 'x\n' > cfg/flag; git add -A
fx_commit s_f2a 2026-12-03T08:00:00+00:00 'feat(cfg)!: drop flat flag'
git mv docs/specs/2026-12-01-a.md docs/specs/2026-12-03-b.md
fx_commit s_f2b 2026-12-03T09:00:00+00:00 'docs: rename spec'
git checkout -q main
fx_merge m_untitled 2026-12-03T10:00:00+00:00 "Merge branch 'f2'" f2
git checkout -q -b f3
printf 'f3\n' > f3.txt; git add -A
fx_commit s_f3 2026-12-04T09:00:00+00:00 "$(printf 'fix: tighten\n\nBREAKING-CHANGE: stricter')"
git checkout -q main
fx_merge m_titled 2026-12-04T10:00:00+00:00 "$(printf "Merge branch 'f3'\n\nfix: tighten check")" f3
git checkout -q -b o1
printf 'o1\n' > o1.txt; git add -A
fx_commit s_o1 2026-12-05T08:00:00+00:00 'feat: one'
git checkout -q main
git checkout -q -b o2
printf 'o2\n' > o2.txt; git add -A
fx_commit s_o2 2026-12-05T08:30:00+00:00 "$(printf 'docs: two\n\n```\nBREAKING CHANGE: example\n```')"
git checkout -q main
fx_merge m_octo 2026-12-05T10:00:00+00:00 "$(printf "Merge branch 'o1' and 'o2'\n\nfeat: octopus of one and two")" o1 o2
git checkout -q -b c
printf 'c\n' > c.txt; git add -A
fx_commit s_c 2026-12-06T08:00:00+00:00 'feat: c'
git checkout -q main
fx_merge m_comment 2026-12-06T09:00:00+00:00 "$(printf "Merge branch 'c'\n\n# Conflicts:\n#\tc.txt\nfeat: c")" c
