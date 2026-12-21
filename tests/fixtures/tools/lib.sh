set -euo pipefail
export GIT_AUTHOR_NAME="Fixture Author" GIT_AUTHOR_EMAIL="author@example.invalid"
export GIT_COMMITTER_NAME="Fixture Committer" GIT_COMMITTER_EMAIL="committer@example.invalid"
export TZ=UTC LC_ALL=C GIT_CONFIG_NOSYSTEM=1

fx_init() {
  git init -q -b main "${1:-.}"
  git -C "${1:-.}" config commit.gpgsign false
  git -C "${1:-.}" config tag.gpgsign false
  git -C "${1:-.}" config core.autocrlf false
  git -C "${1:-.}" config maintenance.auto false
}

fx_starter() {
  (cd "$FIXTURE_PACK/starter/tree" && tar cf - .) | tar xf -
}

fx_record() {
  printf '%s %s\n' "$1" "$(git rev-parse "$2")" >> "$FIXTURE_IDS"
}

fx_commit() {
  local name=$1 date=$2 msg=$3; shift 3
  GIT_AUTHOR_DATE="$date" GIT_COMMITTER_DATE="$date" \
    git -c core.hooksPath=/dev/null commit -q --allow-empty --cleanup=verbatim -m "$msg" "$@"
  [ "$name" = - ] || fx_record "$name" HEAD
}

fx_merge() {
  local name=$1 date=$2 msg=$3; shift 3
  GIT_AUTHOR_DATE="$date" GIT_COMMITTER_DATE="$date" \
    git -c core.hooksPath=/dev/null merge -q --no-ff --no-edit --cleanup=verbatim -m "$msg" "$@"
  [ "$name" = - ] || fx_record "$name" HEAD
}

fx_lines() {
  mkdir -p "$(dirname "$2")"
  if [ "${3:-}" = no-final-lf ]; then
    awk -v n="$1" 'BEGIN{for(i=1;i<=n;i++){printf "line %d", i; if(i<n) printf "\n"}}' > "$2"
  else
    awk -v n="$1" 'BEGIN{for(i=1;i<=n;i++) printf "line %d\n", i}' > "$2"
  fi
}

fx_bytes() {
  mkdir -p "$(dirname "$2")"
  awk -v n="$1" 'BEGIN{for(i=0;i<n;i++) printf "a"}' > "$2"
}

fx_config() { printf '%s' "$1" > agstd.toml; }

fx_rules() { cp "$FIXTURE_PACK/rules/$1" docs/agstd.md; }

fx_starter_commit() {
  fx_init
  fx_starter
  git add -A
  fx_commit root "2026-12-01T09:00:00+00:00" "chore: adopt agstd"
}

fx_change() { mkdir -p src; printf '%s\n' "$1" >> src/work.txt; git add src/work.txt; }

fx_pad() {
  local have; have=$(wc -c < "$1" | tr -d ' ')
  awk -v n="$(( $2 - have ))" 'BEGIN{for(i=0;i<n;i++) printf "a"}' >> "$1"
}

fx_off() {
  printf '\n[modules.%s]\nenabled = false\nreason = "Fixture."\nsource = "https://example.invalid/decision"\ndate = "%s"\n' "$1" "$2"
}

fx_value() { printf '%s %s\n' "$1" "$2" >> "$FIXTURE_IDS"; }

fx_host() {
  local os arch fam host ofam ohost
  os=$(uname -s); arch=$(uname -m)
  case "$os" in Darwin) fam=macos ;; Linux) fam=linux ;; *) echo "unsupported host $os" >&2; return 1 ;; esac
  case "$arch" in arm64|aarch64) arch=arm64 ;; x86_64|amd64) arch=x86_64 ;; *) echo "unsupported arch $arch" >&2; return 1 ;; esac
  host="$fam-$arch"
  if [ "$fam" = macos ]; then ofam=linux; ohost=linux-x86_64; else ofam=macos; ohost=macos-arm64; fi
  THIS_HOST=$host; OTHER_HOST=$ohost; THIS_FAMILY=$fam; OTHER_FAMILY=$ofam
  fx_value this_host "$host"; fx_value other_host "$ohost"
  fx_value this_family "$fam"; fx_value other_family "$ofam"
}

fx_init_sha256() {
  git init -q -b main --object-format=sha256 "${1:-.}"
  git -C "${1:-.}" config commit.gpgsign false
  git -C "${1:-.}" config tag.gpgsign false
  git -C "${1:-.}" config core.autocrlf false
  git -C "${1:-.}" config maintenance.auto false
}

fx_hooks_on() { git config core.hooksPath .githooks; }

fx_cfgdigest() { fx_value "$1" "sha256:$(git show "${2:-HEAD}:agstd.toml" | shasum -a 256 | cut -d' ' -f1)"; }

fx_sum() { shasum -a 256 < "$1" | cut -d' ' -f1; }

fx_script() { mkdir -p "$(dirname "$1")"; cat > "$1"; }

fx_mkresult() { python3 "$FIXTURE_PACK/tools/mkresult.py" --repo . --out ../result.json "$@"; }
