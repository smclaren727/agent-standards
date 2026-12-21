source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git rm -q --cached AGENTS.md
mkdir sub
printf 'other\n' > sub/AGENTS.md
cp "$FIXTURE_CASE/run.sh" ../run.sh
