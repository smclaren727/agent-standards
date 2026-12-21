source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf '#!/bin/sh\nexit 0\n' > .githooks/pre-merge-commit
git add -A
