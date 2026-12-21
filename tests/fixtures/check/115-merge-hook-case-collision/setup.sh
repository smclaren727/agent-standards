source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
blob=$(printf 'other\n' | git hash-object -w --stdin)
git update-index --add --cacheinfo 100755,$blob,.githooks/Pre-Merge-Commit
