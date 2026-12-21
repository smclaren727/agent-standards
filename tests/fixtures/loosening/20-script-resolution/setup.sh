source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[[checks]]
name = "sh"
group = "static"
kind = "check"
cmd = ["bash", "scripts/check.sh", "--strict"]

[[checks]]
name = "tool"
group = "full"
kind = "check"
cmd = ["tools/run", "x"]
TOML
mkdir -p scripts tools
printf 'true\n' > scripts/check.sh
printf 'true\n' > tools/run
printf 'x\n' > x
printf 'b\n' > bash
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
printf 'false\n' > scripts/check.sh
printf 'false\n' > tools/run
printf 'y\n' > x
printf 'c\n' > bash
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
