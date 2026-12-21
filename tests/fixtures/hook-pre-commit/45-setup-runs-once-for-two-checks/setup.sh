source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/install.sh <<'EOS'
rm -rf installed
mkdir installed
cp vendor/dep.txt installed/dep.txt
cp lock.txt installed/lock.txt
EOS
fx_script scripts/one.sh <<'EOS'
cat installed/dep.txt
EOS
fx_script scripts/two.sh <<'EOS'
cat installed/dep.txt
EOS
mkdir -p "$(dirname vendor/dep.txt)"
cat > vendor/dep.txt <<'EOF'
dep v1
EOF
mkdir -p "$(dirname lock.txt)"
cat > lock.txt <<'EOF'
1
EOF
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[setup]]
name = "deps"
cmds = [["sh", "scripts/install.sh"]]
inputs = ["vendor/**", "lock.txt", "scripts/install.sh"]
outputs = ["installed"]

[[checks]]
name = "one"
group = "static"
kind = "check"
cmd = ["sh", "scripts/one.sh"]
needs = ["deps"]

[[checks]]
name = "two"
group = "static"
kind = "check"
cmd = ["sh", "scripts/two.sh"]
needs = ["deps"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_change staged
