source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
blob=$(printf 'ok\n' | git hash-object -w --stdin)
git update-index --add --cacheinfo 100644,$blob,"$(printf 'bad\377')"
printf 'feat: add a\n' > "$FIXTURE_ROOT/msg"
