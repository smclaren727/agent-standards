source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p docs
printf '# AGENTS.md\n\nRules: [docs/agstd.md](docs/agstd.md). Style: [conventions](./docs/conventions.md#top).\n' > AGENTS.md
printf 'c\n' > docs/conventions.md
printf 's\n' > docs/style.md
printf 'o\n' > docs/other.md
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[paths]
rule_docs = ["docs/style.md"]
TOML
printf '# AGENTS.md\n\nRules: [docs/agstd.md](docs/agstd.md). Style: [conventions](./docs/conventions.md#top). New: [new](docs/new.md). Web: [x](https://example.invalid/a.md).\n' > AGENTS.md
printf 'c2\n' > docs/conventions.md
printf 's2\n' > docs/style.md
printf 'o2\n' > docs/other.md
printf 'n\n' > docs/new.md
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
