#!/usr/bin/env python3
"""Run `agstd verify <args>` and print what a case pins: the exit, status, claim,
one line per check (with every skip field for a skipped one) and stderr."""
import json
import subprocess
import sys

p = subprocess.run(["agstd", "verify", *sys.argv[1:]], capture_output=True, text=True)
print("exit", p.returncode)
r = json.loads(p.stdout)
print("status", r["status"], "claim", r["coverage_claim"])
for c in r["checks"]:
    line = f"check {c['name']} {c['status']}"
    if c["status"] == "skipped" or "skip_reason" in c:
        fields = " ".join(f"{k}={json.dumps(c[k])}" for k in ("exit_code", "confinement", "suite_report", "error"))
        line += f" skip_reason={c.get('skip_reason')} duration_ms={c['duration_ms']} {fields}"
    print(line)
for line in p.stderr.splitlines():
    print("err:", line)
