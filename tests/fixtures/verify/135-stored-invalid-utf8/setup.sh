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
printf 'a\n' > src/a.txt
git add src/a.txt
commit=$({
  printf 'tree %s\nparent %s\n' "$(git write-tree)" "$(git rev-parse HEAD)"
  printf 'author Fixture Author <author@example.invalid> 1796288400 +0000\n'
  printf 'committer Fixture Committer <committer@example.invalid> 1796288400 +0000\n'
  printf '\nfeat: add \377\n'
} | git hash-object -t commit -w --literally --stdin)
git update-ref HEAD "$commit"
fx_record c1 HEAD
fx_record head HEAD
fx_record tree 'HEAD^{tree}'
fx_cfgdigest cfgdig HEAD
