for t in $(agstd docs --list); do out=$(agstd docs "$t"); printf '%s\n' "${out%%$'\n'*}"; done
