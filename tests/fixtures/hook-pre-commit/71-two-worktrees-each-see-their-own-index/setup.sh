source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/show.sh <<'EOS'
echo "BRANCH $(git branch --show-current)"
echo "STAGED $(git diff --cached --name-only | paste -sd, -)"
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "show"
group = "static"
kind = "check"
cmd = ["sh", "scripts/show.sh"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
printf 'm\n' > main.txt
git add main.txt
git worktree add -q ../wt -b feature
(cd ../wt && printf 'w\n' > wt.txt && git add wt.txt)
cp "$FIXTURE_CASE/run.sh" ../run.sh
