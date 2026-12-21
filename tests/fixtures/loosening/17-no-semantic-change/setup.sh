source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[[checks]]
name = "fmt"
group = "static"
kind = "check"
cmd = ["cargo", "fmt", "--check"]
TOML
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
cat > agstd.toml <<'TOML'
trunk = 'main'
[tests_policy]
no_acceptance_reason = ''
no_tests_reason = ''
[[checks]]
cmd = ['cargo', 'fmt', '--check']
kind = 'check'
group = 'static'
name = 'fmt'
dir = '.'
TOML
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
