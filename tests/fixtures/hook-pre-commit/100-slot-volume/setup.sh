source "$FIXTURE_PACK/tools/lib.sh"
fx_starter_commit
cat > agstd.toml <<EOT
trunk = "main"

[[checks]]
name = "quiet"
group = "static"
kind = "check"
cmd = ["true"]

[tests_policy]
no_tests_reason = ""
no_acceptance_reason = ""
EOT
git add -A
fx_commit base 2026-12-02T09:00:00+00:00 'chore: configure checks'
python3 - <<'PY'
import os, sys, time
from pathlib import Path

root = Path.cwd().parent
cache = "Library/Caches" if sys.platform == "darwin" else ".cache"
slots = Path.home() / cache / "agstd/slots"
slots.mkdir(parents=True, exist_ok=True)
dev = root.stat().st_dev
for i, (name, device) in enumerate([
    ("gone", dev), ("offline", dev + 1), ("legacy", None), ("expired", dev + 1)
], 1):
    slot = slots / f"{i:016x}"
    slot.mkdir()
    slot.with_suffix(".stamps").mkdir()
    lock = slot.with_suffix(".lock")
    data = os.fsencode(root / name / "checkout")
    if device is not None:
        data += b"\0" + str(device).encode()
    lock.write_bytes(data)
    if name == "expired":
        old = time.time() - 15 * 86400
        os.utime(lock, (old, old))
PY
cp "$FIXTURE_CASE/run.sh" ../run.sh
