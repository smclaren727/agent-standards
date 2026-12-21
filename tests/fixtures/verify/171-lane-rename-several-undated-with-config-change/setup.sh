source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/lane.sh"
spec() { printf '# %s\n\nThe %s spec.\n\n' "$1" "$1"; for i in 1 2 3 4 5 6 7 8; do printf 'Rule %s: the %s keeps its promise number %s.\n' "$i" "$1" "$i"; done; }
other() { printf '# %s\n\n' "$1"; for i in 1 2 3 4 5 6 7 8; do printf 'Entirely unrelated prose, sentence %s, about weather and tides for %s.\n' "$i" "$1"; done; }
base_hook() {
mkdir -p docs/specs
spec greet > docs/specs/greet.md
{ spec wave; printf 'See [greet](greet.md).\n'; } > docs/specs/wave.md
spec hail > docs/specs/hail.md
}
FX_BASE_HOOK=base_hook
real_finish=$(declare -f fx_finish_lane)
fx_finish_lane() { :; }
fx_lane none bare
eval "$real_finish"
printf '#!/bin/sh\necho "hello, world"\n' > src/greet.sh
git add src/greet.sh
fx_commit feat 2026-12-04T09:00:00+00:00 'feat: greet the world'
printf '\n# note\n' >> agstd.toml
git add agstd.toml
fx_commit cfg 2026-12-05T09:00:00+00:00 'chore: note in the config'
git mv docs/specs/greet.md docs/specs/2026-12-10-greet.md
git mv docs/specs/wave.md docs/specs/2026-12-10-wave.md
git mv docs/specs/hail.md docs/specs/2026-12-10-hail.md
sed 's/(greet.md)/(2026-12-10-greet.md)/' docs/specs/2026-12-10-wave.md > docs/specs/w.tmp && mv docs/specs/w.tmp docs/specs/2026-12-10-wave.md
git add docs/specs
fx_commit ren 2026-12-06T09:00:00+00:00 'docs(spec): date the spec names'
fx_assert_renames 3
fx_finish_lane
