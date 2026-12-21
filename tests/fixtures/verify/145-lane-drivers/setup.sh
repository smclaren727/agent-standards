source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/lane.sh"
fx_lane none drivers
git config diff.shell.binary true
git config diff.mine.xfuncname '^NEVER'
