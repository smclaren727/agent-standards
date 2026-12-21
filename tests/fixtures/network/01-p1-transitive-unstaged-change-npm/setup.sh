source "$FIXTURE_PACK/tools/lib.sh"
export npm_config_cache="$TMPDIR/npm-cache"
trap 'rm -rf "$npm_config_cache"' EXIT
fx_starter_commit
mkdir -p scripts src
fx_script scripts/show.sh <<'EOS'
node -e 'console.log("lib: " + require("lib") + " " + require("lib/package.json").version)'
EOS
mkdir -p "$(dirname package.json)"
cat > package.json <<'EOF'
{
  "name": "toy",
  "version": "1.0.0",
  "private": true,
  "dependencies": {"lib": "file:vendor/lib"}
}
EOF
mkdir -p "$(dirname vendor/lib/package.json)"
cat > vendor/lib/package.json <<'EOF'
{
  "name": "lib",
  "version": "1.0.0",
  "main": "index.js"
}
EOF
mkdir -p "$(dirname vendor/lib/index.js)"
cat > vendor/lib/index.js <<'EOF'
module.exports = "v1";
EOF
mkdir -p "$(dirname .gitignore)"
cat > .gitignore <<'EOF'
node_modules/
EOF
printf 'base\n' > src/work.txt
cat > agstd.toml <<EOT
trunk = "main"

[[setup]]
name = "npm"
cmds = [["sh", "-c", "npm ci --offline --no-audit --no-fund --install-links > /dev/null 2>&1"]]
inputs = ["package.json", "package-lock.json", "vendor/**"]
outputs = ["node_modules"]
tools = ["npm", "node"]

[[checks]]
name = "show"
group = "static"
kind = "check"
cmd = ["sh", "scripts/show.sh"]
needs = ["npm"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
npm install --package-lock-only --offline --no-audit --no-fund > /dev/null 2>&1
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
printf 'module.exports = "staged-v2";\n' > vendor/lib/index.js
git add vendor/lib/index.js
npm ci --offline --no-audit --no-fund --install-links > /dev/null 2>&1
printf 'module.exports = "unstaged-v3";\n' > vendor/lib/index.js
npm ci --offline --no-audit --no-fund --install-links >/dev/null 2>&1

cp "$FIXTURE_CASE/run.sh" ../run.sh
