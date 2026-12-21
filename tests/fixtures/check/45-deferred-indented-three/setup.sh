source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > BACKLOG.md <<'MD'
# Backlog

   ```
## Deferred
   ```
MD
git add -A
