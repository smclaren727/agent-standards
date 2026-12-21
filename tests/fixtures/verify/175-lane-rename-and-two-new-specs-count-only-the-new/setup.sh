source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/lane.sh"
spec() { printf '# %s\n\nThe %s spec.\n\n' "$1" "$1"; for i in 1 2 3 4 5 6 7 8; do printf 'Rule %s: the %s keeps its promise number %s.\n' "$i" "$1" "$i"; done; }
other() { printf '# %s\n\n' "$1"; for i in 1 2 3 4 5 6 7 8; do printf 'Entirely unrelated prose, sentence %s, about weather and tides for %s.\n' "$i" "$1"; done; }
base_hook() {
mkdir -p docs/specs
spec greet > docs/specs/2026-12-10-greet.md
}
FX_BASE_HOOK=base_hook
real_finish=$(declare -f fx_finish_lane)
fx_finish_lane() { :; }
fx_lane none bare
eval "$real_finish"
printf '#!/bin/sh\necho "hello, world"\n' > src/greet.sh
git add src/greet.sh
fx_commit feat 2026-12-04T09:00:00+00:00 'feat: greet the world'
git mv docs/specs/2026-12-10-greet.md docs/specs/2026-12-11-greet.md
fx_commit ren 2026-12-05T09:00:00+00:00 'docs(spec): rename the greeting spec'
spec wave > docs/specs/2026-12-12-wave.md
spec zing > docs/specs/2026-12-13-zing.md
git add docs/specs
fx_commit new 2026-12-06T09:00:00+00:00 'docs(spec): wave and zing'
fx_assert_renames 1
fx_finish_lane
