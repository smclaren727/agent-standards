source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[[checks]]
name = "web-lint"
group = "static"
kind = "check"
cmd = ["node", "scripts/run-lint.mjs"]
dir = "web"
TOML
mkdir -p web/scripts
printf 'process.exit(0)\n' > web/scripts/run-lint.mjs
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
TOML
git rm -q web/scripts/run-lint.mjs
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
