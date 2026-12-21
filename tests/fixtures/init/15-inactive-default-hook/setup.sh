source "$FIXTURE_PACK/tools/lib.sh"
fx_init
printf '#!/bin/sh\nexit 0\n' > .git/hooks/pre-push
chmod 644 .git/hooks/pre-push
