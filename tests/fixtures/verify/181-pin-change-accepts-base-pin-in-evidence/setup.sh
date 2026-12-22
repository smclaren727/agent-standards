source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/lane.sh"
base_hook() { printf 'v0.1.0\n' > .agstd-version; }
FX_BASE_HOOK=base_hook
real_finish=$(declare -f fx_finish_lane)
fx_finish_lane() { :; }
fx_lane none
eval "$real_finish"
printf 'v0.2.0\n' > .agstd-version
ev=docs/evidence/2026-12-10-greet.json
sed 's/"lane@v0\.2\.0"/"lane@v0.1.0"/' "$ev" > ../ev.tmp && cat ../ev.tmp > "$ev" && rm ../ev.tmp
grep -q '"lane@v0.1.0"' "$ev"
git add -A
fx_commit pin 2026-12-06T09:00:00+00:00 'chore: move the pin'
fx_finish_lane
cp "$FIXTURE_CASE/run.sh" ../run.sh
