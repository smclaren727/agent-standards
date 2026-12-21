source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/build.sh <<'EOS'
git show HEAD:sample | grep -qx good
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
awk 'BEGIN { for (i=0;i<801;i++) print "good" }' > sample
git add sample
fx_commit c1 2026-12-03T09:00:00+00:00 'feat: big'
fx_record head HEAD
fx_record tree 'HEAD^{tree}'
fx_cfgdigest cfgdig HEAD
original=$(git rev-parse HEAD)
printf 'bad\n' > sample
git add sample
fx_commit - 2026-12-03T09:00:00+00:00 'feat: big' --amend
replacement=$(git rev-parse HEAD)
git reset --hard -q "$original"
git replace "$original" "$replacement"
