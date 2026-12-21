source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
mkdir -p web
printf 'export default []\n' > web/eslint.config.js
printf '{}\n' > package.json
printf 'defmodule X do end\n' > mix.exs
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: base'
git branch base
cat > agstd.toml <<'TOML'
trunk = "main"

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""

[paths]
tool_configs = ["custom/*.yaml"]
TOML
mkdir -p custom
printf 'a: 1\n' > custom/lint.yaml
printf 'export default [1]\n' > web/eslint.config.js
printf '{"scripts":{"test":"true"}}\n' > package.json
printf 'defmodule Y do end\n' > mix.exs
printf '[tool.ruff]\n' > pyproject.toml
printf '{}\n' > web/tsconfig.build.json
git add -A
fx_commit head 2026-12-03T09:00:00+00:00 'chore: head'
