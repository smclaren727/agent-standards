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
trunk = "main"

[limits]
max_file_lines = 1000

[tests_policy]
no_tests_reason = "Docs only."
no_acceptance_reason = ""

[modules.arch_map]
enabled = false
reason = "One subsystem."
source = "https://example.invalid/d"
date = "2026-12-03"

[[checks]]
name = "fmt"
group = "static"
kind = "check"
cmd = ["cargo", "fmt", "--check"]
timeout_secs = 60

[[checks]]
name = "clippy"
group = "static"
kind = "check"
cmd = ["cargo", "clippy"]

[[exceptions]]
rule = "limits.max_file_lines"
scope = "generated/**"
date = "2026-12-03"
source = "https://example.invalid/g"
instead = "Reviewed by diff."
TOML
sed -e '/^## Module: arch_map$/,/^- A change to the architecture/d' -e 's/`comments`, `arch_map`, `workflow_lane`\./`comments`, `workflow_lane`./' -e 's/at or below 800 lines/at or below 800 lines (up to 1,000 by exception)/' docs/agstd.md > d.tmp && mv d.tmp docs/agstd.md
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
