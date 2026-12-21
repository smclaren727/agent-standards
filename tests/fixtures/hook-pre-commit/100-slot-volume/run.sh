set -e
agstd hook pre-commit 2>../err
sed "s|$(cd .. && pwd -P)/|R/|g" ../err >&2
rm ../err
case $(uname -s) in Darwin) S="$HOME/Library/Caches/agstd/slots" ;; *) S="$HOME/.cache/agstd/slots" ;; esac
for p in "$S"/000000000000000*; do echo "${p##*/}"; done
