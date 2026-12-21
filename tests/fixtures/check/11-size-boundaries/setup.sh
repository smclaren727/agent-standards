source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
fx_lines 800 a800.txt
fx_lines 801 b801.txt
fx_lines 800 c800-nolf.txt no-final-lf
fx_lines 801 d801-nolf.txt no-final-lf
: > e-empty.txt
git add -A
