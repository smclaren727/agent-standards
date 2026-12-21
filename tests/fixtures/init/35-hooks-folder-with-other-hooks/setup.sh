source "$FIXTURE_PACK/tools/lib.sh"
fx_init
mkdir .githooks
printf '#!/bin/sh\nexec echo push\n' > .githooks/pre-push
printf '#!/bin/sh\nexec eslint .\n' > .githooks/pre-commit
chmod 755 .githooks/pre-push .githooks/pre-commit
