source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/lint.sh <<'EOS'
echo "check in $(basename "$(pwd)"), setup in $(cat out/where.txt)"
EOS
mkdir -p "$(dirname sub/keep.txt)"
cat > sub/keep.txt <<'EOF'
keep
EOF
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[setup]]
name = "deps"
cmds = [["sh", "-c", "mkdir -p out && basename \"\$(pwd)\" > out/where.txt"]]
inputs = ["sub/keep.txt"]
outputs = ["sub/out"]
dir = "sub"

[[checks]]
name = "lint"
group = "static"
kind = "check"
cmd = ["sh", "../scripts/lint.sh"]
dir = "sub"
needs = ["deps"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change staged
