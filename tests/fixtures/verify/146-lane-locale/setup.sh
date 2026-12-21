source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/lane.sh"
fx_lane none locale
if locale -a | grep -ix 'en_US.UTF-8' >/dev/null; then fx_value utf8 en_US.UTF-8; else fx_value utf8 C.UTF-8; fi
fx_value path "$PATH"
fx_value realgit "$(command -v git)"
fx_script shim/git <<'EOS'
#!/bin/sh
case "$1" in
  --attr-source=*) [ "$LC_ALL" = C ] || exit 1 ;;
esac
exec "$REAL_GIT" "$@"
EOS
chmod +x shim/git
