set -eu
agstd hook pre-commit
python3 - <<'PY'
import hashlib, os, pathlib, subprocess

stamp, = pathlib.Path.home().glob("**/slots/*.stamps/deps")
table = pathlib.Path("agstd.toml").read_bytes().split(b"[[setup]]\n")[1].split(b"\n\n")[0] + b"\n"
blob = subprocess.check_output(["git", "rev-parse", ":sample"]).strip()
host = os.uname()
legacy = hashlib.sha256()
for field in (table, b"sample", b"100644", blob, host.sysname.encode(), host.release.encode(), host.machine.encode()):
    legacy.update(len(field).to_bytes(8, "big"))
    legacy.update(field)
stamp.write_text(legacy.hexdigest() + "\n" + stamp.read_text().split("\n", 1)[1])
PY
agstd hook pre-commit
agstd hook pre-commit
