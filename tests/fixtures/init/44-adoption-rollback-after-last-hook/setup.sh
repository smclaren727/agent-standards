source "$FIXTURE_PACK/tools/lib.sh"
fx_init
mkdir .githooks
printf '#!/bin/sh\nexit 0\n' > .githooks/pre-push
chmod 755 .githooks/pre-push
printf '# Ours\n' > AGENTS.md
