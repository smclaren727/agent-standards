agstd --version >../v; echo "exit $?"
echo "lines $(wc -l < ../v | tr -d ' ')"
echo "matching $(grep -Ecx 'agstd v0\.2\.0 \(([0-9a-f]{12}(-modified)?|unknown)\)' ../v)"
rm ../v
