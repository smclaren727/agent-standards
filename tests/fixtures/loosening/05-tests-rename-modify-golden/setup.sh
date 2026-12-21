source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[paths]
golden_paths = ["golden/**"]
TOML
mkdir -p tests golden src
printf 'def test_a():\n    assert True\n' > tests/a_test.py
printf 'out\n' > golden/out.txt
printf 'x\n' > src/x.py
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
git mv tests/a_test.py tests/b_test.py
printf 'new\n' > golden/out.txt
printf 'def test_c():\n    pass\n' > tests/c_test.py
printf 'y\n' > src/x.py
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
