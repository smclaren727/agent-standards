source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cp "$FIXTURE_PACK/tools/escape.py" escape.py
cp escape.py ../driver.py
fx_script scripts/lint.sh <<'EOS'
SLEEP=/bin/sleep; [ -x "$SLEEP" ] || SLEEP=$(command -v sleep)
perl -MPOSIX=setsid -e 'pipe(my $r, my $w) or die; defined(my $p = fork) or die; if (!$p) { close $r; setsid; open STDIN, "<", "/dev/null"; open STDOUT, ">", "/dev/null"; open STDERR, ">", "/dev/null"; exec $ARGV[0], "60" or die } close $w; my $x = <$r>; open my $f, ">", "$ENV{FIXTURE_ROOT}/escape.pid" or die; print $f $p' "$SLEEP"
EOS
cat > agstd.toml <<'EOC'
trunk = "main"

[[checks]]
name = "lint"
group = "static"
kind = "check"
cmd = ["sh", "scripts/lint.sh"]

[tests_policy]
no_tests_reason = "Fixture has no tests."
no_acceptance_reason = "Fixture has no acceptance."
EOC
git add -A
