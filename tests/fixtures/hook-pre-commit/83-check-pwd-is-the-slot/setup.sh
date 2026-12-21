source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "env"
group = "static"
kind = "check"
dir = "src"
cmd = ["python3", "-c", "import os; assert os.environ['PWD'] == os.getcwd()"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change staged
