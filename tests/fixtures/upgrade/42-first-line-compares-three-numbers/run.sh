for pin in v0.1.9 v0.2.1 v1.0.0 v0.02.0; do
  printf '%s\n' "$pin" > .agstd-version
  out=$(agstd upgrade 2>&1); printf '%s\n' "${out%%$'\n'*}"
done
printf 'v0.2.0\n' > .agstd-version
