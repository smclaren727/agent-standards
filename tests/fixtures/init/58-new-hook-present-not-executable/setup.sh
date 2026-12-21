source "$FIXTURE_PACK/tools/lib.sh"
fx_init
mkdir .githooks
printf '#!/bin/sh\n' > .githooks/pre-merge-commit
chmod 644 .githooks/pre-merge-commit
