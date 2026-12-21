source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
git config i18n.logOutputEncoding ISO-8859-1
fx_change x
fx_commit c1 2026-12-02T09:00:00+00:00 "$(printf 'feat: caf\303\251')"
