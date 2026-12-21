source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/build.sh <<'EOS'
exit 0
EOS
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "build"
group = "full"
kind = "check"
cmd = ["sh", "scripts/build.sh"]

[tests_policy]
no_tests_reason = "Fixture has no tests."
no_acceptance_reason = "Fixture has no acceptance."
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure verification'
git switch -q -c feature
git switch -q -c side
printf 'a\n' > src/a.txt
git add src/a.txt
fx_commit c1 2026-12-03T09:00:00+00:00 'fix: side work'
git switch -q feature
git merge -q --no-ff --no-commit side
merged=$(git write-tree)
nomsg=$(GIT_AUTHOR_DATE=2026-12-03T09:30:00+00:00 GIT_COMMITTER_DATE=2026-12-03T09:30:00+00:00 git commit-tree "$merged" -p HEAD -p side </dev/null)
git reset -q --hard "$nomsg"
fx_record c2 HEAD
fx_record head HEAD
fx_record tree 'HEAD^{tree}'
fx_cfgdigest cfgdig HEAD
