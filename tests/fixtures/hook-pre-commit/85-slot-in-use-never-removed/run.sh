R=$(cd "$FIXTURE_ROOT" && pwd -P)
case $(uname -s) in Darwin) S="$HOME/Library/Caches/agstd/slots" ;; *) S="$HOME/.cache/agstd/slots" ;; esac
key() { printf %s "$1" | shasum -a 256 | cut -c1-16; }
slot_for() { git clone -q . "../$1" && (cd "../$1" && agstd hook pre-commit >/dev/null 2>&1); key "$R/$1"; }
hook() { agstd hook pre-commit 2>../err; echo "exit $?"; sed "s|$R/|R/|g" ../err | sort >&2; rm ../err; }
k=$(slot_for busy)
rm -rf ../busy
python3 -c 'import fcntl, os, sys, time
f = open(sys.argv[1], "a"); fcntl.flock(f, fcntl.LOCK_EX); open(sys.argv[2], "w").close()
while not os.path.exists(sys.argv[3]): time.sleep(0.05)' "$S/$k.lock" ../ready ../release &
while [ ! -e ../ready ]; do sleep 0.05; done
hook
[ -d "$S/$k" ] && echo "held slot kept"
touch ../release; wait
hook
[ -e "$S/$k" ] || [ -e "$S/$k.lock" ] || echo "released slot removed"
rm -f ../ready ../release
