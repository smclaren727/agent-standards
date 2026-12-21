source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
rm ROADMAP.md
printf '#!/bin/sh\nexec agstd hook pre-commit "$@"\necho ours\n' > .githooks/pre-commit
