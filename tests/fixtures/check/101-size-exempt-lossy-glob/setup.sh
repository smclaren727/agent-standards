source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[paths]
size_exempt = ["bad\uFFFD"]

[[exceptions]]
rule = "paths.size_exempt"
scope = "bad\uFFFD"
date = "2026-12-01"
source = "https://example.invalid/bad"
instead = "Fixture."
TOML
git add -A
fx_lines 801 ../blob.txt
blob=$(git hash-object -w ../blob.txt)
rm ../blob.txt
git update-index --add --cacheinfo 100644,$blob,"$(printf 'bad\377')"
