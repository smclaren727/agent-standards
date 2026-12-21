source "$FIXTURE_PACK/tools/lib.sh"
fx_init
mkdir .githooks
printf '#!/bin/sh\n' > hook-real
chmod 755 hook-real
ln -s ../hook-real .githooks/pre-commit
