source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
fx_script check.sh <<'EOS'
case "$SCENARIO" in
    ignored-hup)
        touch "$FIXTURE_ROOT/ready"
        while test -e "$FIXTURE_ROOT/ready"; do sleep 1; done
        ;;
    hup)
        sleep 15 &
        echo "$!" > "$FIXTURE_ROOT/pid"
        wait
        ;;
    interrupt) echo ran > "$FIXTURE_ROOT/ran" ;;
esac
EOS
cat > agstd.toml <<'EOT'
trunk = "main"

[[checks]]
name = "quiet"
group = "static"
kind = "check"
cmd = ["sh", "check.sh"]

[tests_policy]
no_tests_reason = "Fixture has no tests."
no_acceptance_reason = "Fixture has no acceptance."
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
cp "$FIXTURE_PACK/tools/signals.py" ../signals.py
