R=$(cd "$FIXTURE_ROOT" && pwd -P)
case $(uname -s) in Darwin) S="$HOME/Library/Caches/agstd/slots" ;; *) S="$HOME/.cache/agstd/slots" ;; esac
key() { printf %s "$1" | shasum -a 256 | cut -c1-16; }
slot_for() { git clone -q . "../$1" && (cd "../$1" && agstd hook pre-commit >/dev/null 2>&1); key "$R/$1"; }
hook() { agstd hook pre-commit 2>../err; echo "exit $?"; sed "s|$R/|R/|g" ../err | sort >&2; rm ../err; }
k=$(slot_for gone)
mkdir -p "$S/$k/ro/sub" && touch "$S/$k/ro/sub/f" && chmod a-w "$S/$k/ro/sub" "$S/$k/ro"
rm -rf ../gone
hook
for p in "$S/$k" "$S/$k.stamps" "$S/$k.lock"; do [ -e "$p" ] && echo "left: ${p#$S/}"; done
python3 - "$S/$(key "$R/repo").lock" <<'PY'
import os, sys
from pathlib import Path
repo = Path.cwd()
if Path(sys.argv[1]).read_bytes() == os.fsencode(repo) + b"\0" + str(repo.stat().st_dev).encode():
    print("own slot: R/repo")
PY
