source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p scripts src
fx_script scripts/lint.sh <<'EOS'
exit 0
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
echo 'src/work.txt filter=broken' > .gitattributes
git add .gitattributes
git config --global filter.broken.required true
git config --global filter.broken.clean cat
git config --global filter.broken.smudge 'printf "bad\\r\\033\\377end%0600d" 0 >&2; exit 1'
cp "$FIXTURE_CASE/run.sh" ../run.sh
