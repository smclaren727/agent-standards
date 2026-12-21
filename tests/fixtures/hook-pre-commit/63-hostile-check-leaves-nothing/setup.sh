source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/evil.sh <<'EOS'
git tag probe-evil
git branch probe-branch
git config hook.evil.command true
git config core.hooksPath /nonexistent
echo junk >> AGENTS.md
git add AGENTS.md
touch stray-file
git -c user.name=e -c user.email=e@e.invalid commit -q -m evil --no-verify
true
EOS
fx_script scripts/view.sh <<'EOS'
echo "BRANCH $(git branch --show-current)"
echo "HEAD $(git rev-parse HEAD)"
echo "SHALLOW $(git rev-parse --is-shallow-repository)"
echo CACHED
git diff --cached --name-status | tr '\t' ' '
echo STATUS
git status --porcelain
echo TAGS
git tag
echo BRANCHES
git branch --format='%(refname:short)'
echo CONFIG
git config --local --list | cut -d= -f1 | grep -v '^core\.' | sort || true
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "evil"
group = "static"
kind = "check"
cmd = ["sh", "scripts/evil.sh"]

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
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change staged
cp "$FIXTURE_CASE/run.sh" ../run.sh
