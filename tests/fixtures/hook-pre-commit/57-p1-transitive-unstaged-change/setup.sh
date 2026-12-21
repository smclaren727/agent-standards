source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/install.sh <<'EOS'
rm -rf installed
mkdir installed
cp vendor/dep.txt installed/dep.txt
cp lock.txt installed/lock.txt
EOS
fx_script scripts/show.sh <<'EOS'
echo "dep: $(cat installed/dep.txt)"
echo "lock: $(cat installed/lock.txt)"
EOS
mkdir -p "$(dirname vendor/dep.txt)"
cat > vendor/dep.txt <<'EOF'
dep v1
EOF
mkdir -p "$(dirname lock.txt)"
cat > lock.txt <<'EOF'
1
EOF
mkdir -p "$(dirname .gitignore)"
cat > .gitignore <<'EOF'
installed/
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
name = "show"
group = "static"
kind = "check"
cmd = ["sh", "scripts/show.sh"]
needs = ["deps"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
printf 'staged-v2\n' > vendor/dep.txt
git add vendor/dep.txt
printf 'unstaged-v3\n' > vendor/dep.txt
mkdir -p installed
printf 'unstaged-v3\n' > installed/dep.txt
printf '1\n' > installed/lock.txt
