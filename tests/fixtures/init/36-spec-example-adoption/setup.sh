source "$FIXTURE_PACK/tools/lib.sh"
fx_init
mkdir .githooks
printf '# Ours\n' > AGENTS.md
printf '# Ours\n\n## Deferred\n' > BACKLOG.md
printf '#!/bin/sh\nexec eslint .\n' > .githooks/pre-commit
chmod 755 .githooks/pre-commit
