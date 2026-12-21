source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/lane.sh"
spec() { printf '# %s\n\nThe %s spec.\n\n' "$1" "$1"; for i in 1 2 3 4 5 6 7 8; do printf 'Rule %s: the %s keeps its promise number %s.\n' "$i" "$1" "$i"; done; }
other() { printf '# %s\n\n' "$1"; for i in 1 2 3 4 5 6 7 8; do printf 'Entirely unrelated prose, sentence %s, about weather and tides for %s.\n' "$i" "$1"; done; }
base_hook() {
spec notes > src/notes.md
}
FX_BASE_HOOK=base_hook
real_finish=$(declare -f fx_finish_lane)
fx_finish_lane() { :; }
fx_lane none bare
eval "$real_finish"
mkdir -p docs/specs
git mv src/notes.md docs/specs/2026-12-11-notes.md
fx_commit ren 2026-12-05T09:00:00+00:00 'docs(spec): move the notes into a spec'
fx_assert_renames 0
fx_finish_lane
