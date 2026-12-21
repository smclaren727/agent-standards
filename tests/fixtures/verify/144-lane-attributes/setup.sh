source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/lane.sh"
fx_lane none full
git config diff.default.binary true
git config diff.default.xfuncname '^NEVER'
printf '%s\n' '* -diff' > .gitattributes
