source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[paths]
size_exempt = ["caf?.txt"]

[[exceptions]]
rule = "paths.size_exempt"
scope = "caf?.txt"
date = "2026-12-01"
source = "https://example.invalid/cafe"
instead = "Fixture."
TOML
fx_lines 900 plain.txt
git add -A
fx_lines 900 ../cafe.txt
blob=$(git hash-object -w ../cafe.txt)
rm ../cafe.txt
git update-index --add --cacheinfo 100644,$blob,"$(printf 'caf\303\251.txt')"
