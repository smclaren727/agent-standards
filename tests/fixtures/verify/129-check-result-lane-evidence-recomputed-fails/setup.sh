source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/lane.sh"
fx_lane spec-sha full
fx_mkresult --base "$(git rev-parse HEAD~3)" --set "/test_first_evidence=$(cat docs/evidence/2026-12-10-greet.json)"
git clone -q . ../clone2
