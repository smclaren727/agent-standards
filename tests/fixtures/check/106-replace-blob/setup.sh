source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
printf "one\n" > sample
git add sample
blob=$(awk 'BEGIN {for (i=0;i<801;i++) print "line"}' | git hash-object -w --stdin)
printf "%s" "$blob" > replacement
