source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/lint.sh <<'EOS'
echo "lint ok"
EOS
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "lint"
group = "static"
kind = "check"
cmd = ["sh", "scripts/lint.sh"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_lines 801 src/big.txt
GIT_INDEX_FILE=../alt.idx git read-tree HEAD
GIT_INDEX_FILE=../alt.idx git update-index --add --cacheinfo 100644,"$(git hash-object -w src/big.txt)",src/big.txt
