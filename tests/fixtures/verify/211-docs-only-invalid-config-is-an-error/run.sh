agstd verify "$1" > ../result.json 2>../err; echo "exit $?"
sed 's/\(agstd: error: agstd\.toml: \).*/\1/' ../err
rm ../result.json ../err
