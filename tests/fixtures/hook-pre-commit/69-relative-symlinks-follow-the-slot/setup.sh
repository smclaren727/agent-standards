source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/show.sh <<'EOS'
echo "link: $(readlink link)"
cat link
echo "dirlink: $(ls dirlink | paste -sd, -)"
EOS
mkdir -p "$(dirname src/target.txt)"
cat > src/target.txt <<'EOF'
base
EOF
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
ln -s src/target.txt link
ln -s src dirlink
git add link dirlink
fx_commit - 2026-12-02T10:00:00+00:00 'chore: add links'
printf 'staged\n' > src/target.txt
git add src/target.txt
printf 'unstaged\n' > src/target.txt
