import fcntl
import hashlib
import json
import os
from pathlib import Path
import signal
import subprocess
import sys
import time

scenario, command = sys.argv[1:]
cache = "Library/Caches" if sys.platform == "darwin" else ".cache"
slots = Path.home() / cache / "agstd/slots"
key = hashlib.sha256(os.getcwdb()).hexdigest()[:16]
lock = str(slots / f"{key}.lock")
pidfile = Path("../pid")
result = Path("../result.json")
err = Path("../err")
args = ["hook", "pre-commit"] if command == "hook" else ["verify", "HEAD", "--out", str(result)]
os.environ["SCENARIO"] = scenario


deadline = time.monotonic() + 30


def until(ready):
    while not ready():
        if time.monotonic() >= deadline:
            raise TimeoutError(scenario)
        time.sleep(0.02)


def gone():
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return True
    return False


if scenario in ("release", "interrupt"):
    held = open(lock, "a")
    fcntl.flock(held, fcntl.LOCK_EX | fcntl.LOCK_NB)
elif scenario == "cleanup":
    first = slots / "0000000000000000.lock"
    padding = "x" * (4 * 1024 * 1024)
    first.write_text(padding)
    os.utime(first, (0, 0))
    later = slots / "ffffffffffffffff.lock"
    later.write_text(str(slots / "gone"))
elif scenario == "temp":
    old, fresh, busy = [slots / name for name in (".tmpold", ".tmpfresh", ".tmpbusy")]
    for path in (old, fresh, busy):
        path.mkdir()
    guard = os.open(busy, os.O_RDONLY)
    fcntl.flock(guard, fcntl.LOCK_EX | fcntl.LOCK_NB)
    for path in (old, busy):
        os.utime(path, (0, 0))


def configure_signals():
    signal.signal(signal.SIGINT, signal.SIG_DFL)
    signal.signal(signal.SIGHUP, signal.SIG_IGN if scenario == "ignored-hup" else signal.SIG_DFL)


with err.open("w") as stderr:
    child = subprocess.Popen(
        ["agstd", *args],
        stderr=subprocess.PIPE if scenario == "cleanup" else stderr,
        preexec_fn=configure_signals,
    )
    try:
        if scenario == "ignored-hup":
            ready = Path("../ready")
            until(ready.exists)
            child.send_signal(signal.SIGHUP)
            ready.unlink()
        elif scenario == "hup":
            until(lambda: pidfile.exists() and pidfile.read_text().strip())
            pid = int(pidfile.read_text())
            pidfile.unlink()
            child.send_signal(signal.SIGHUP)
        elif scenario in ("release", "interrupt"):
            until(lambda: f"slot busy: waiting for {lock}\n" in err.read_text())
            if scenario == "release":
                held.close()
            else:
                child.send_signal(signal.SIGINT)
        elif scenario == "cleanup":
            until(lambda: not first.exists())
            reported = result.exists()
            child.send_signal(signal.SIGINT)
            _, log = child.communicate(timeout=max(0, deadline - time.monotonic()))
            suffix = f"slot removed: {padding} (unused 14 days)\n".encode()
            assert log.endswith(suffix)
            stderr.write(log[:-len(suffix)].decode())
            stderr.flush()
        code = child.wait(timeout=max(0, deadline - time.monotonic()))
    finally:
        if child.poll() is None:
            child.kill()
            child.wait(timeout=5)
        sys.stderr.write(err.read_text().replace(lock, "LOCK").replace(str(slots), "SLOTS"))
        err.unlink()

if scenario == "hup":
    try:
        until(gone)
    finally:
        if not gone():
            os.kill(pid, signal.SIGKILL)
elif scenario == "cleanup":
    later.unlink()
    if command == "verify":
        assert reported and json.loads(result.read_text())["status"] == "pass"
        result.unlink()
elif scenario == "temp":
    assert not old.exists()
    fresh.rmdir()
    busy.rmdir()
sys.exit(code if code >= 0 else 128 - code)
