source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git rm -q --cached AGENTS.md ROADMAP.md docs/agstd.md .githooks/pre-merge-commit
recase() { mv "$1" ../recase.tmp && mv ../recase.tmp "$2"; }
recase AGENTS.md agents.md
recase ROADMAP.md Roadmap.md
recase docs Docs
recase .githooks/pre-merge-commit .githooks/Pre-Merge-Commit
cp "$FIXTURE_CASE/run.sh" ../run.sh
