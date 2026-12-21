source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
rm ROADMAP.md
printf '#!/bin/sh\n# should run agstd hook pre-commit\nexit 0\n' > .githooks/pre-merge-commit
