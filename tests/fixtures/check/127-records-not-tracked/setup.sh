source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git rm -q --cached ROADMAP.md docs/agstd.md AGENTS.md GLOSSARY.md .githooks/pre-commit
git rm -q BACKLOG.md
chmod 644 .githooks/pre-commit
rm AGENTS.md && ln -s nowhere AGENTS.md
rm GLOSSARY.md && mkdir GLOSSARY.md
mkdir src
cp "$FIXTURE_CASE/run.sh" ../run.sh
