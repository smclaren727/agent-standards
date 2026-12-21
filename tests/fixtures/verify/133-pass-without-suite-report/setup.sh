source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/lane.sh"
fx_lane none full
fx_mkresult --set '/checks/1/suite_report=null' --base "$(git rev-parse HEAD~3)" --set "/test_first_evidence=$(cat docs/evidence/2026-12-10-greet.json)"
git clone -q . ../clone2
