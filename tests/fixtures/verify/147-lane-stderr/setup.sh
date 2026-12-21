source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/lane.sh"
fx_lane none full
fx_value path "$PATH"
fx_value realgit "$(command -v git)"
fx_script shim/git <<'EOS'
#!/bin/sh
case "$1" in
  --attr-source=*) printf 'unknown\toption\n%0600d' 0 >&2; exit 129 ;;
esac
exec "$REAL_GIT" "$@"
EOS
chmod +x shim/git
