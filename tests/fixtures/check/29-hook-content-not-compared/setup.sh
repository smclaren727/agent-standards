source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf '#!/bin/sh\nexec agstd hook pre-commit "$@"\necho extra\n' > .githooks/pre-commit
