source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/lane.sh"
real_finish=$(declare -f fx_finish_lane)
fx_finish_lane() { :; }
fx_lane none undeclared
eval "$real_finish"
mkdir -p docs/specs
printf '# Alpha\n\nThe alpha feature.\n' > docs/specs/2026-12-11-alpha.md
printf '# Beta\n\nThe beta feature.\n' > docs/specs/2026-12-12-beta.md
git add docs/specs
fx_commit more 2026-12-06T09:00:00+00:00 'docs(spec): more specs'
fx_finish_lane
