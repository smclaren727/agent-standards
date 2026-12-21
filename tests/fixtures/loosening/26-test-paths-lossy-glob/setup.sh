source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git branch base
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[paths]
test_paths = ["bad\uFFFD"]
TOML
git add agstd.toml
blob=$(printf 'x\n' | git hash-object -w --stdin)
git update-index --add --cacheinfo 100644,$blob,"$(printf 'bad\377')"
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
