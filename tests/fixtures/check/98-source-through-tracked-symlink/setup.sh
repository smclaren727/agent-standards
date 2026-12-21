source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[[exceptions]]
rule = "comments.build_data"
scope = "src/**"
date = "2026-12-01"
source = "decisions/record.md"
instead = "Moved with the code later."

TOML
mkdir notes; printf "x
" > notes/record.md
ln -s notes decisions
git add agstd.toml decisions
