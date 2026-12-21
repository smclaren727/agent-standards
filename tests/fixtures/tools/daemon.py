import os
from pathlib import Path
import re
import subprocess
import sys
import time

path = Path(os.environ["FIXTURE_ROOT"]) / "daemon.pid"
if sys.argv[1:] in ([], ["empty-arg"]):
    extra = [""] if sys.argv[1:] else []
    with open(os.devnull, "wb") as sink:
        daemon = subprocess.Popen(
            [sys.executable, "-c", "import time; time.sleep(60)", *extra],
            start_new_session=True, stdout=sink, stderr=sink,
        )
    path.write_text(str(daemon.pid))
    sys.exit(0)

setup = sys.argv[1] == "setup"
label = "setup deps" if setup else "check quiet"
prefix = "setup deps: ran (first run)\n" if setup else ""
try:
    hook = subprocess.run(["agstd", "hook", "pre-commit"], stderr=subprocess.PIPE,
                          text=True, timeout=20)
    pid = int(path.read_text())
    assert hook.returncode == 0, hook
    assert re.fullmatch(rf"killed {pid} .+: outlived {label}\n",
                        hook.stderr.removeprefix(prefix)), hook.stderr
    deadline = time.monotonic() + 3
    while True:
        try:
            os.kill(pid, 0)
        except ProcessLookupError:
            break
        assert time.monotonic() < deadline, pid
        time.sleep(0.02)
finally:
    path.unlink(missing_ok=True)
