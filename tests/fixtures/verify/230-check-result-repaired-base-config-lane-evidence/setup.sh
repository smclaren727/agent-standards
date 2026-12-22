source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/lane.sh"
# the base pins v0.1.0 and its agstd.toml does not parse
base_hook() {
  cp agstd.toml "$FIXTURE_ROOT/agstd.toml.good"
  printf 'trunk = \n' > agstd.toml
  printf 'v0.1.0\n' > .agstd-version
}
FX_BASE_HOOK=base_hook
real_finish=$(declare -f fx_finish_lane)
fx_finish_lane() { :; }
fx_lane none
eval "$real_finish"
# the candidate repairs the config, moves the pin and keeps evidence at the old one
cp ../agstd.toml.good agstd.toml
rm ../agstd.toml.good
printf 'v0.2.0\n' > .agstd-version
python3 -I - docs/evidence/2026-12-10-greet.json <<'EOS'
import json, sys
evidence = json.load(open(sys.argv[1]))
evidence["prompts_used"] = ["brief-tester@v0.1.0", "lane@v0.1.0"]
json.dump(evidence, open(sys.argv[1], "w"), indent=2)
EOS
git add -A
fx_commit pin 2026-12-06T09:00:00+00:00 'fix: repair the config and move the pin'
fx_finish_lane
cp "$FIXTURE_CASE/run.sh" ../run.sh
