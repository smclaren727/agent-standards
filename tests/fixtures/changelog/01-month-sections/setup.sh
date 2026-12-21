source "$FIXTURE_PACK/tools/lib.sh"
fx_init
fx_starter
mkdir -p src
printf 'start\n' > src/work.txt
git add -A
fx_commit root 2026-11-28T10:00:00+00:00 'chore: adopt agstd'
mkdir -p docs/specs
printf '# Old\n' > docs/specs/2026-11-01-old.md
git add -A
fx_commit c_oldspec 2026-11-29T10:00:00+00:00 'docs: add old plan spec'
fx_change tz; fx_commit c_tz 2026-12-01T01:30:00+05:00 'fix: timezone edge early'
fx_change feat; fx_commit c_feat 2026-12-02T09:00:00+00:00 'feat(cli): add init'
fx_change fix; fx_commit c_fix 2026-12-03T09:00:00+00:00 'fix: handle empty repo'
fx_change docs; fx_commit c_docs 2026-12-03T10:00:00+00:00 'docs: explain init'
fx_change test; fx_commit c_test 2026-12-04T09:00:00+00:00 'test: cover init'
fx_change chore; fx_commit c_chore 2026-12-04T11:00:00+00:00 'chore: tidy'
fx_change perf; fx_commit c_perf 2026-12-05T09:00:00+00:00 'perf: faster walk'
perf=$(git rev-parse HEAD)
fx_change bang; fx_commit c_bang 2026-12-06T09:00:00+00:00 'feat(api)!: drop v0 endpoint'
fx_change footer; fx_commit c_footer 2026-12-07T09:00:00+00:00 "$(printf 'fix: tighten parser\n\nBREAKING CHANGE: rejects tabs')"
fx_change fenced; fx_commit c_fenced 2026-12-08T09:00:00+00:00 "$(printf 'feat: document footers\n\n```\nBREAKING CHANGE: example\n```')"
fx_change rcc; fx_commit c_revert_cc 2026-12-09T09:00:00+00:00 'revert: undo perf change'
fx_change rgit; fx_commit c_revert_git 2026-12-10T09:00:00+00:00 "$(printf 'Revert "perf: faster walk"\n\nThis reverts commit %s.' "$perf")"
fx_change fixup; fx_commit c_fixup 2026-12-11T09:00:00+00:00 'fixup! fix: handle empty repo'
fx_change wip; fx_commit c_wip 2026-12-12T09:00:00+00:00 'WIP'
printf '# Verify\n' > docs/specs/2026-12-13-verify.md
git add -A
fx_commit c_spec_add 2026-12-13T09:00:00+00:00 'docs(spec): add verify spec'
git mv docs/specs/2026-12-13-verify.md docs/specs/2026-12-14-verify-v1.md
fx_commit c_spec_ren 2026-12-14T09:00:00+00:00 'feat(spec)!: rename verify spec'
git rm -q docs/specs/2026-11-01-old.md
fx_commit c_spec_del 2026-12-15T09:00:00+00:00 'chore: drop old plan spec'
printf 'more\n' >> docs/specs/2026-12-14-verify-v1.md
git add -A
fx_commit c_spec_mod 2026-12-16T09:00:00+00:00 'docs: edit verify spec'
fx_change style; fx_commit c_style 2026-12-17T09:00:00+00:00 'style: format'
fx_change refactor; fx_commit c_refactor 2026-12-18T09:00:00+00:00 'refactor: split walker'
fx_change build; fx_commit c_build 2026-12-19T09:00:00+00:00 'build: bump toolchain'
fx_change ci; fx_commit c_ci 2026-12-20T09:00:00+00:00 'ci: cache deps'
fx_change late; fx_commit c_tz2 2026-12-31T22:00:00-05:00 'fix: timezone edge late'
