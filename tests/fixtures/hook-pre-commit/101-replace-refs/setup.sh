source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
fx_script lint.sh <<'EOS'
git show :sample | grep -qx bad || exit 1
cat sample | grep -qx bad || exit 1
test -z "$(git for-each-ref refs/replace/)" || exit 1
test "$(git config --local core.useReplaceRefs)" = false || exit 1
echo "lint ok"
EOS
cat >> agstd.toml <<'EOT'

[[checks]]
name = "lint"
group = "static"
kind = "check"
cmd = ["sh", "lint.sh"]
EOT
printf 'bad\n' > sample
git add -A
git replace "$(git rev-parse :sample)" "$(printf 'good\n' | git hash-object -w --stdin)"
