source "$FIXTURE_PACK/tools/lib.sh"
fx_init
fx_starter
mkdir -p scripts src
fx_script scripts/view.sh <<'EOS'
echo "BRANCH $(git branch --show-current)"
if git rev-parse -q --verify HEAD >/dev/null; then echo "HEAD born"; else echo "HEAD none"; fi
echo "STAGED $(git diff --cached --name-only | wc -l | tr -d " ")"
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "view"
group = "static"
kind = "check"
cmd = ["sh", "scripts/view.sh"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
