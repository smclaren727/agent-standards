import os
from pathlib import Path
import re
import shutil
import subprocess
import sys
import time

root = Path(os.environ["FIXTURE_ROOT"])
pidfile = root / "escape.pid"
SLEEP = "/bin/sleep" if os.path.exists("/bin/sleep") else shutil.which("sleep")
NONDUMPABLE = ("import ctypes, os, time; libc = ctypes.CDLL(None, use_errno=True); "
               "import sys; assert (libc.ptrace(31, 0, 0, 0) if sys.platform == 'darwin' "
               "else libc.prctl(4, 0, 0, 0, 0)) == 0; os.write(1, b'ready'); os.close(1); "
               "time.sleep(60)")
MEMORY = ("import os, time; data = bytearray(256 << 20)\n"
          "for i in range(0, len(data), 4096):\n"
          "    data[i] = 1\n"
          "os.write(1, b'ready'); os.close(1); time.sleep(60)")
ZOMBIE = ("import ctypes, threading, time; "
          "threading.Thread(target=time.sleep, args=(60,)).start(); "
          "ctypes.CDLL(None).pthread_exit(None)")
LINUX = sys.platform.startswith("linux")


def daemonize(argv, env, detach):
    """Double fork into a new session; the grandchild execs argv. The starter
    returns once the grandchild has exec'd (the pipe closes on exec) and its
    parent has exited. On macOS that parent first waits half a second: S8 lets
    a grandchild escape when its parent exits before agstd lists its children."""
    r, w = os.pipe()
    if os.fork():
        os.close(w)
        os.read(r, 1)
        os.wait()
        return
    os.close(r)
    os.setsid()
    if os.fork():
        if sys.platform == "darwin":
            time.sleep(0.5)
        os._exit(0)
    pidfile.write_text(str(os.getpid()))
    null = os.open(os.devnull, os.O_RDWR)
    for fd in (0, 1, 2):
        os.dup2(null, fd)
    if detach:
        os.chdir("/")
        os.closerange(3, w)
        os.closerange(w + 1, 1024)
    os.execve(argv[0], argv, env)


worker = root / "worker.pid"
foreign = root / "foreign.pid"
trigger = root / "fork-now"


def await_file(path):
    deadline = time.monotonic() + 8
    while not path.exists() or not path.stat().st_size:
        assert time.monotonic() < deadline, path
        time.sleep(0.01)


def await_zombie(pid):
    deadline = time.monotonic() + 8
    while True:
        stat = Path(f"/proc/{pid}/stat").read_text()
        if stat.rsplit(")", 1)[1].split()[0] == "Z" and len(os.listdir(f"/proc/{pid}/task")) > 1:
            return
        assert time.monotonic() < deadline, stat
        time.sleep(0.01)


def supervise(kind):
    pidfile.write_text(str(os.getpid()))
    if kind == "setup":
        await_file(trigger)
    child = subprocess.Popen([SLEEP, "60"])
    assert child.poll() is None
    worker.write_text(str(child.pid))
    child.wait()


def start(kind):
    if kind == "second":
        trigger.write_text("go")
        await_file(worker)
        Path("deps").mkdir()
        return
    if kind in ("tree", "setup"):
        subprocess.Popen([sys.executable, __file__, "supervise", kind],
                         start_new_session=True, stdout=subprocess.DEVNULL,
                         stderr=subprocess.DEVNULL)
        await_file(worker if kind == "tree" else pidfile)
        return
    if kind == "wrapper":
        await_file(foreign)
        kind = "python-sleep"
    if kind == "group":
        child = subprocess.Popen([SLEEP, "60"], stdout=subprocess.DEVNULL,
                                 stderr=subprocess.DEVNULL)
        pidfile.write_text(str(child.pid))
        assert os.getpgid(child.pid) == os.getpgrp() and child.poll() is None
        return
    if kind in ("doublefork", "daemon"):
        return daemonize([SLEEP, "60"], os.environ, kind == "daemon")
    if kind == "clearenv":
        return daemonize([sys.executable, "-c", "import time; time.sleep(60)"], {}, False)
    if kind in ("memory", "zombie") and not LINUX:
        kind = "python-self"
    argv = {
        "python-self": [sys.executable, "-c", "import time; time.sleep(60)"],
        "python-sleep": [SLEEP, "60"],
        "nondumpable": [sys.executable, "-c", NONDUMPABLE],
        "memory": [sys.executable, "-c", MEMORY],
        "zombie": [sys.executable, "-c", ZOMBIE],
    }[kind]
    ready = kind in ("nondumpable", "memory")
    with open(os.devnull, "r+b") as null:
        child = subprocess.Popen(argv, start_new_session=True, stdin=null,
                                 stdout=subprocess.PIPE if ready else null, stderr=null)
    if ready:
        assert child.stdout.read() == b"ready"
    if kind == "zombie":
        await_zombie(child.pid)
    pidfile.write_text(str(child.pid))


def alive(pid):
    try:
        os.kill(pid, 0)
    except ProcessLookupError:
        return False
    return True


def drive(kind):
    args = ["agstd", "hook", "pre-commit"]
    if kind == "wrapper":
        args = ["sh", "-c", '(sleep 1; "$1" 60 & echo $! > "$FIXTURE_ROOT/foreign.pid") '
                '>/dev/null 2>&1 & exec agstd hook pre-commit', "sh", SLEEP]
    try:
        hook = subprocess.run(args, capture_output=True, text=True, timeout=20)
        sys.stdout.write(hook.stdout)
        print(f"exit {hook.returncode}")
        label = "setup deps" if kind == "setup" else "check lint"
        lines = hook.stderr.splitlines()
        if kind == "setup":
            lines.remove("setup deps: ran (first run)")
        paths = [pidfile, worker] if kind in ("tree", "setup") else [pidfile]
        pids = [int(path.read_text()) for path in paths]
        assert len(set(pids)) == len(pids)
        deadline = time.monotonic() + 3
        for pid in pids:
            line = next((s for s in lines if re.fullmatch(
                rf"killed {pid} .+: outlived {label}", s)), None)
            if line:
                lines.remove(line)
            if kind == "wrapper" and sys.platform.startswith("linux"):
                assert not line and alive(pid)
                lines.remove(f"leftovers of {label} not swept: "
                             "a running process agstd did not start")
                continue
            while alive(pid) and time.monotonic() < deadline:
                time.sleep(0.02)
            gone = not alive(pid)
            if kind == "wrapper":
                assert line and gone
            else:
                print("reported" if line else "silent")
                print("gone" if gone else "survived")
        assert not lines, lines
        if kind == "wrapper":
            assert alive(int(foreign.read_text()))
            print("wrapper safe")
    finally:
        for path in (pidfile, worker, foreign, trigger):
            path.unlink(missing_ok=True)


{"start": start, "drive": drive, "supervise": supervise}[sys.argv[1]](sys.argv[2])
