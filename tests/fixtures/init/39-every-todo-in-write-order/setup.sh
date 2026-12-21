source "$FIXTURE_PACK/tools/lib.sh"
fx_init
mkdir .githooks
printf '# Ours\n' > AGENTS.md
printf '# Ours\n' > BACKLOG.md
printf '#!/bin/sh\nexit 0\n' > .githooks/pre-commit
printf '#!/bin/sh\nexit 0\n' > .githooks/commit-msg
printf '#!/bin/sh\nexit 0\n' > .githooks/pre-merge-commit
chmod 755 .githooks/*
