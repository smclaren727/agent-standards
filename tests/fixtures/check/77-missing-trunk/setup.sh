source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf '[tests_policy]\nno_tests_reason = ""\n' > agstd.toml
git add -A
