R=$(cd "$FIXTURE_ROOT" && pwd -P)
case $(uname -s) in Darwin) S="$HOME/Library/Caches/agstd/slots" ;; *) S="$HOME/.cache/agstd/slots" ;; esac
key() { printf %s "$1" | shasum -a 256 | cut -c1-16; }
slot_for() { git clone -q . "../$1" && (cd "../$1" && agstd hook pre-commit >/dev/null 2>&1); key "$R/$1"; }
hook() { agstd hook pre-commit 2>../err; echo "exit $?"; sed "s|$R/|R/|g" ../err | sort >&2; rm ../err; }
age() { python3 -c 'import os, sys, time; t = time.time() - int(sys.argv[2]) * 86400; os.utime(sys.argv[1], (t, t))' "$1" "$2"; }
old=$(slot_for old)
recent=$(slot_for recent)
mkdir -p "$S/0123456789abcdef" && : > "$S/0123456789abcdef.lock"
mkdir -p "$S/fedcba9876543210" && : > "$S/fedcba9876543210.lock"
age "$S/$old.lock" 15; age "$S/0123456789abcdef.lock" 15
age "$S/$recent.lock" 13; age "$S/fedcba9876543210.lock" 13
hook
[ -e "$S/$old" ] || echo "old removed"
[ -d "$S/$recent" ] && echo "recent kept"
[ -e "$S/0123456789abcdef" ] || echo "empty old removed"
[ -d "$S/fedcba9876543210" ] && echo "empty recent kept"
rm -rf ../old ../recent
