source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/show.sh <<'EOS'
if [ -d src/thing ]; then echo "dir: $(ls src/thing | paste -sd, -)"; else echo "file: $(cat src/thing)"; fi
EOS
mkdir -p "$(dirname src/thing)"
cat > src/thing <<'EOF'
was a file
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
fx_change staged
cp "$FIXTURE_CASE/run.sh" ../run.sh
