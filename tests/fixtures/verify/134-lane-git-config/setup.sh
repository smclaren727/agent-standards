source "$FIXTURE_PACK/tools/lib.sh"
source "$FIXTURE_PACK/tools/lane.sh"
fx_lane none full
cat > "$FIXTURE_ROOT/home/.gitconfig" <<'EOF'
[diff]
    noprefix = true
    algorithm = histogram
    context = 10
    mnemonicPrefix = true
    external = false
[core]
    quotePath = false
    bigFileThreshold = 1
EOF
