source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
rm ROADMAP.md
printf '#!/bin/sh\nexit 0\n' > .githooks/commit-msg
