source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/onlya.sh <<'EOS'
test "$(git diff --cached --name-only | paste -sd, -)" = "src/a.txt"
EOS
mkdir -p "$(dirname src/a.txt)"
cat > src/a.txt <<'EOF'
a
EOF
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "onlya"
group = "static"
kind = "check"
cmd = ["sh", "scripts/onlya.sh"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
fx_hooks_on
printf 'a2\n' > src/a.txt
printf 'b\n' > src/b.txt
git add src/a.txt src/b.txt
git write-tree >/dev/null
