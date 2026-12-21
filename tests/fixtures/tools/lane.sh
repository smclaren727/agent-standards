fx_patch() {
  env -u GIT_EXTERNAL_DIFF -u GIT_DIFF_OPTS -u GIT_LITERAL_PATHSPECS -u GIT_GLOB_PATHSPECS -u GIT_NOGLOB_PATHSPECS -u GIT_ICASE_PATHSPECS LC_ALL=C GIT_ATTR_NOSYSTEM=1 \
    git --attr-source="$(git hash-object -t tree --stdin </dev/null)" -c core.quotePath=true -c diff.suppressBlankEmpty=false -c core.bigFileThreshold=512m -c core.looseCompression=1 -c core.attributesFile=/dev/null -c diff.default.binary=auto -c 'diff.default.xfuncname=^[a-zA-Z_$].*' \
    diff --binary --full-index --no-color --no-ext-diff --no-textconv --no-renames --no-relative \
    --diff-algorithm=myers --indent-heuristic -U3 --inter-hunk-context=0 \
    --src-prefix=a/ --dst-prefix=b/ -O/dev/null --submodule=short --ignore-submodules=none "$@"
}

fx_lane() {
  local mutation=$1 variant=${2:-full}
  local stem=2026-12-10-greet ev=$FIXTURE_ROOT/ev
  fx_starter_commit
  mkdir -p tools src
  fx_script tools/run-tests.sh <<'EOS'
#!/bin/sh
passed=0
failed=0
for t in tests/*.sh; do
  [ -e "$t" ] || continue
  if sh "$t" >/dev/null 2>&1; then passed=$((passed + 1)); else failed=$((failed + 1)); fi
done
executed=$((passed + failed))
echo "executed $executed passed $passed failed $failed"
if [ -n "${AGSTD_SUITE_REPORT:-}" ]; then
  printf '{"schema":"agstd-json/v1","completed":true,"selection":null,"counts":{"executed":%d,"passed":%d,"failed":%d,"skipped":0,"todo":0,"cancelled":0},"empty_reason":null}\n' \
    "$executed" "$passed" "$failed" > "$AGSTD_SUITE_REPORT"
fi
[ "$failed" -eq 0 ]
EOS
  printf '#!/bin/sh\necho hello\n' > src/greet.sh
  fx_config 'trunk = "main"

[paths]
test_paths = ["tests/**"]

[[checks]]
name = "tests"
group = "full"
kind = "suite"
cmd = ["sh", "tools/run-tests.sh"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = "Fixture has no acceptance."
'
  if [ "$variant" = laneoff ]; then
    fx_config "$(cat agstd.toml)$(fx_off workflow_lane 2026-12-02)"
    fx_rules comments-arch_map.md
  fi
  if [ "$variant" = plan ]; then
    mkdir -p docs/plans
    printf '# Greeting plan\n\nThe greeter prints "hello, world".\n' > docs/plans/$stem.md
  fi
  case $variant in full|undeclared|plan|drivers|locale) ;; *) mkdir -p tests; printf '#!/bin/sh\nexit 0\n' > tests/ok.sh ;; esac
  if [ "$variant" = drivers ]; then
    printf '*.sh diff=shell\n*.txt diff=mine\n' > .gitattributes
  fi
  if [ "$variant" = drivers ] || [ "$variant" = locale ]; then
    mkdir -p tests
    printf 'Caf\351\n1\n2\n3\n4\nold\n' > tests/header.txt
  fi
  if [ -n "${FX_BASE_HOOK:-}" ]; then "$FX_BASE_HOOK"; fi
  git add -A
  fx_commit base0 2026-12-02T09:00:00+00:00 'chore: configure the toy'
  mkdir -p "$ev"
  git rev-parse HEAD > "$ev/base0"
  git switch -q -c feature
  case $variant in
    bare) fx_finish_lane; return ;;
    nospec)
      printf '#!/bin/sh\necho "hello, world"\n' > src/greet.sh
      git add src/greet.sh
      fx_commit feat 2026-12-04T09:00:00+00:00 'feat: greet the world'
      fx_finish_lane; return ;;
    speconly)
      mkdir -p docs/specs
      printf '# Greeting\n\nThe greeter prints a greeting.\n' > docs/specs/$stem.md
      git add docs/specs
      fx_commit spec 2026-12-03T09:00:00+00:00 'docs(spec): greeting'
      fx_finish_lane; return ;;
    plan) git rm -q docs/plans/$stem.md ;;
  esac
  mkdir -p docs/specs
  printf '# Greeting\n\nThe greeter prints "hello, world".\n' > docs/specs/$stem.md
  git add docs/specs
  fx_commit spec 2026-12-03T09:00:00+00:00 'docs(spec): greeting'
  if [ "$variant" = laneoff ]; then
    printf '#!/bin/sh\necho "hello, world"\n' > src/greet.sh
    git add src/greet.sh
    fx_commit feat 2026-12-04T09:00:00+00:00 'feat: greet the world'
    fx_finish_lane; return
  fi
  mkdir -p tests
  git rev-parse HEAD > "$ev/spec_commit"
  git rev-parse "HEAD:docs/specs/$stem.md" > "$ev/spec_sha"
  printf 'docs/specs/%s.md\n' "$stem" > "$ev/spec_path"
  sh tools/run-tests.sh > /dev/null 2>&1 && echo 0 > "$ev/baseline.rc" || echo $? > "$ev/baseline.rc"
  printf '#!/bin/sh\nout=$(sh src/gret.sh)\n[ "$out" = "hello, world" ]\n' > tests/greet.sh
  git add tests/greet.sh
  fx_patch --cached "$(cat "$ev/base0")" -- ':(glob)tests/**' > "$ev/a1.patch"
  sh tools/run-tests.sh > /dev/null 2>&1 && echo 0 > "$ev/a1.rc" || echo $? > "$ev/a1.rc"
  printf '#!/bin/sh\nout=$(sh src/greet.sh)\n[ "$out" = "hello, world" ]\n' > tests/greet.sh
  git add tests/greet.sh
  fx_patch --cached "$(cat "$ev/base0")" -- ':(glob)tests/**' > "$ev/a2.patch"
  sh tools/run-tests.sh > /dev/null 2>&1 && echo 0 > "$ev/a2.rc" || echo $? > "$ev/a2.rc"
  fx_value a1sha "$(fx_sum "$ev/a1.patch")"; fx_sum "$ev/a1.patch" > "$ev/a1.sha"
  fx_value a2sha "$(fx_sum "$ev/a2.patch")"; fx_sum "$ev/a2.patch" > "$ev/a2.sha"
  printf '#!/bin/sh\necho "hello, world"\n' > src/greet.sh
  printf '#!/bin/sh\nout=$(sh src/greet.sh)\n[ "$out" = "hello, world" ] && [ -n "$out" ]\n' > tests/greet.sh
  printf '#!/bin/sh\nout=$(sh src/greet.sh)\n[ "$out" = "hello, world" ]\n' > tests/greet-twice.sh
  if [ -f tests/header.txt ]; then
    printf 'Caf\351\n1\n2\n3\n4\nnew\n' > tests/header.txt
  fi
  git add src/greet.sh tests
  sh tools/run-tests.sh > /dev/null
  fx_commit feat 2026-12-04T09:00:00+00:00 'feat: greet the world'
  fx_patch "$(cat "$ev/base0")" HEAD -- ':(glob)tests/**' | shasum -a 256 | cut -d' ' -f1 > "$ev/final.sha"
  fx_value finalsha "$(cat "$ev/final.sha")"
  fx_value specblob "$(cat "$ev/spec_sha")"
  if [ "$variant" != undeclared ] && [ "$variant" != plan ]; then
    python3 "$FIXTURE_PACK/tools/mkevidence.py" "$ev" "docs/evidence/$stem.json" "$mutation"
    git add docs/evidence
    fx_commit ev 2026-12-05T09:00:00+00:00 'docs(evidence): record the test-first run'
  fi
  fx_finish_lane
}

fx_assert_renames() {
  local want=$1 got
  got=$(git diff-tree -r --name-status -M "$(cat "$FIXTURE_ROOT/ev/base0")" HEAD -- ':(top)docs/specs/' | grep -c '^R' || true)
  [ "$got" = "$want" ] || { echo "expected $want renames, git reports $got" >&2; exit 1; }
}

fx_finish_lane() {
  fx_record head HEAD
  fx_record tree 'HEAD^{tree}'
  fx_cfgdigest cfgdig HEAD
}
