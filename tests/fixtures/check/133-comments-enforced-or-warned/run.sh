show() { "$@" 2>&1; echo "exit $?"; }
cp agstd.toml ../base.toml
cp docs/agstd.md ../rules.bak
cfg() { echo "# $1"; cp ../base.toml agstd.toml; printf "$2" >> agstd.toml; show agstd check; }
lint='\n[[checks]]\nname = "lint"\ngroup = "static"\nkind = "check"\ncmd = ["true"]\n'
build='\n[[checks]]\nname = "build"\ngroup = "full"\nkind = "check"\ncmd = ["true"]\n'
cfg "no check" ""
cfg unmarked "$lint"
cfg "empty list" "${lint}enforces = []\n"
cfg marked "${lint}enforces = [\"comments\"]\n"
cfg "marked full, repeated, beside another" "$lint${build}enforces = [\"comments\", \"comments\"]\n"
cp "$FIXTURE_PACK/rules/arch_map-workflow_lane.md" docs/agstd.md
off='\n[modules.comments]\nenabled = false\nreason = "Fixture."\nsource = "https://example.invalid/decision"\ndate = "2026-12-02"\n'
cfg "off, unmarked" "$off"
cfg "off, marked" "$off${lint}enforces = [\"comments\"]\n"
cp ../base.toml agstd.toml
cp ../rules.bak docs/agstd.md
rm ../base.toml ../rules.bak
