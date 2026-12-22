import hashlib
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile


def git(*args):
    return subprocess.check_output(["git", *args]).strip()


def check(status=0):
    log.write_text("")
    result = subprocess.run(["agstd", "check", "--staged"], capture_output=True)
    assert (result.returncode, result.stderr) == (status, b""), result
    return result.stdout


with tempfile.TemporaryDirectory() as tmp:
    repo = Path(tmp).resolve() / "copy"
    shutil.copytree(".", repo)
    os.chdir(repo)
    key = hashlib.sha256(os.fsencode(repo)).hexdigest()[:16]
    cache = "Library/Caches" if sys.platform == "darwin" else ".cache"
    facts = Path.home() / cache / "agstd/facts" / key
    log = Path(tmp) / "reads"
    shim = Path(tmp) / "git"
    os.environ["REAL_GIT"] = shutil.which("git")
    os.environ["LOG"] = str(log)
    shim.write_text(r"""#!/bin/sh
case " $* " in
    *" cat-file --batch "*) while IFS= read -r oid; do
        printf '%s\n' "$oid" >> "$LOG" || exit 1
        printf '%s\n' "$oid"
    done | "$REAL_GIT" "$@" ;;
    *) exec "$REAL_GIT" "$@" ;;
esac
""")
    shim.chmod(0o755)
    os.environ["PATH"] = tmp + os.pathsep + os.environ["PATH"]
    oid = git("rev-parse", ":sample")
    cold = check()
    assert oid in log.read_bytes()
    assert check() == cold
    assert oid not in log.read_bytes(), "unchanged sample read again"
    _, records = facts.read_bytes().split(b" ", 1)
    facts.write_bytes(b"agstd-facts/v1 " + records)
    assert check() == cold and oid in log.read_bytes(), "reused v1 facts"
    assert facts.read_bytes().startswith(b"agstd-facts/v2 ")
    facts.write_bytes(b"broken")
    assert check() == cold and oid in log.read_bytes()
    assert facts.read_bytes() != b"broken"
    with open("agstd.toml", "a") as config:
        config.write("\n[limits]\nmax_file_lines = 500\n")
    shutil.copyfile(Path(os.environ["FIXTURE_PACK"]) / "rules/lowered-500-lines.md", "docs/agstd.md")
    git("add", "-A")
    assert check(1) == b"warn: comments: no check enforces this module\nfail: sample: 501 lines, limit 500\ncheck: 1 failed\n"
    assert oid not in log.read_bytes()
    with open("sample", "ab") as sample:
        sample.write(b"\0")
    git("add", "sample")
    assert check() == cold and git("rev-parse", ":sample") in log.read_bytes()
    assert check() == cold and git("rev-parse", ":sample") not in log.read_bytes()
    sys.stdout.buffer.write(cold)
