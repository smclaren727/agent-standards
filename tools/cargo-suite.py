#!/usr/bin/env python3
"""Run `cargo test --locked --offline` and write its agstd-json/v1 report.

The report goes to the path in AGSTD_SUITE_REPORT. Cargo's output passes
through to stderr. Each test binary is one part, counted from libtest's
`test result:` line; a binary with no such line is an incomplete part,
counted from its `test <name> ... <outcome>` lines. Ignored tests are
skips. A part whose counts differ from its announced `running N tests`
is incomplete. Filtered or measured tests make the run incomplete, because this
wrapper never selects: it removes AGSTD_FIXTURE, the fixture pack's
filter, from cargo's environment. For tests/fixtures_pack.rs the fresh
fixture-report.txt replaces only the fixture_pack test with cases and table rows.
Only network cases can skip. Missing or invalid evidence and zero executed
cases make the part incomplete. An incomplete run exits nonzero.
"""

import json
import os
from pathlib import Path
import re
import subprocess
import sys

HEADER = re.compile(r"^\s+(Running|Doc-tests)\s+(.+?)(\s+\(.*\))?\s*$")
BINARY = re.compile(r"(?:.*/)?fixtures_pack-[0-9a-f]+")
START = re.compile(r"^running (\d+) tests?$")
CASE = re.compile(r"^test (.+) \.\.\. (ok|FAILED|ignored)\b")
RESULT = re.compile(
    r"^test result: (?:ok|FAILED)\. (\d+) passed; (\d+) failed; (\d+) ignored; "
    r"(\d+) measured; (\d+) filtered out"
)


def counts(passed, failed, skipped):
    return {
        "executed": passed + failed,
        "passed": passed,
        "failed": failed,
        "skipped": skipped,
        "todo": 0,
        "cancelled": 0,
    }


SUMMARY = re.compile(
    r"(\d+) of (\d+) failed \((\d+) cases, (\d+) table rows\): "
    r"(\d+) setup failed, (\d+) harness errors, (\d+) result mismatches; (\d+) skipped"
)


def fixture_tally(path):
    try:
        lines = path.read_text(encoding="utf-8").splitlines()
        match = SUMMARY.fullmatch(lines[-1]) if lines else None
        if not match:
            return None
        failed, total, cases, rows, setup, harness, mismatch, skipped = map(int, match.groups())
    except (OSError, ValueError):
        return None
    skips = [line for line in lines if line.startswith("SKIPPED ")]
    if len(skips) != skipped or any(
        not re.fullmatch(r"SKIPPED network/[^/]+ \(needs AGSTD_FX_NETWORK=1\)", line)
        for line in skips
    ):
        return None
    executed = total - skipped
    if (total != cases + rows or failed != setup + harness + mismatch
            or skipped > cases or failed > executed):
        return None
    return [executed - failed, failed, skipped]


def main():
    report_path = os.environ.get("AGSTD_SUITE_REPORT")
    if not report_path:
        print("cargo-suite: AGSTD_SUITE_REPORT is not set", file=sys.stderr)
        return 2

    env = {k: v for k, v in os.environ.items() if k != "AGSTD_FIXTURE"}
    fixture_path = Path(env.get("CARGO_TARGET_DIR", "target")) / "fixture-report.txt"
    fixture_path.unlink(missing_ok=True)
    try:
        proc = subprocess.Popen(
            ["cargo", "test", "--locked", "--offline", "--color", "never"],
            stdin=subprocess.DEVNULL,
            env=env,
            stdout=subprocess.PIPE,
            stderr=subprocess.STDOUT,
            text=True,
            errors="replace",
        )
    except FileNotFoundError:
        print("cargo-suite: cargo: not found", file=sys.stderr)
        return 2

    parts = []
    name = None
    part = None
    fixture = False
    fixtures = []
    for line in proc.stdout:
        sys.stderr.write(line)
        line = line.rstrip("\n")
        m = HEADER.match(line)
        if m:
            name = m.group(2) if m.group(1) == "Running" else f"doc-tests {m.group(2)}"
            fixture = m.group(1) == "Running" and (
                name == "tests/fixtures_pack.rs"
                or BINARY.fullmatch(name) is not None
                or BINARY.fullmatch((m.group(3) or "").strip()[1:-1]) is not None
            )
            part = None
            continue
        m = START.match(line)
        if m:
            part = {
                "name": name or f"part {len(parts) + 1}",
                "completed": False,
                "announced": int(m.group(1)),
                "tally": [0, 0, 0],
            }
            parts.append(part)
            if fixture:
                fixtures.append(part)
                part["wrappers"] = []
            fixture = False
            name = None
            continue
        if part is None:
            continue
        m = CASE.match(line)
        if m:
            outcome = ("ok", "FAILED", "ignored").index(m.group(2))
            part["tally"][outcome] += 1
            if m.group(1) == "fixture_pack":
                if "wrappers" in part:
                    part["wrappers"].append(outcome)
                else:
                    part["unidentified_pack"] = True
            continue
        m = RESULT.match(line)
        if m:
            passed, failed, ignored, measured, filtered = (int(g) for g in m.groups())
            summary = [passed, failed, ignored]
            if "wrappers" not in part:
                part["tally"] = summary
            part["completed"] = (
                not part.get("unidentified_pack")
                and part["tally"] == summary
                and line.startswith("test result: FAILED.") == bool(failed)
                and measured == 0
                and filtered == 0
                and passed + failed + ignored == part["announced"]
            )
            part = None
    code = proc.wait()
    for p in fixtures:
        tally = fixture_tally(fixture_path) if len(fixtures) == 1 else None
        wrappers = p["wrappers"]
        p["completed"] = (
            p["completed"] and p["tally"][2] == 0
            and tally is not None and sum(tally[:2]) > 0
            and wrappers == [int(tally[1] > 0)]
        )
        for outcome in wrappers:
            p["tally"][outcome] -= 1
        if tally is not None:
            p["tally"] = [a + b for a, b in zip(p["tally"], tally)]

    out_parts = [
        {"name": p["name"], "completed": p["completed"], "counts": counts(*p["tally"])}
        for p in parts
    ]
    total = [sum(p["tally"][i] for p in parts) for i in range(3)]
    report = {
        "schema": "agstd-json/v1",
        "completed": len(fixtures) == 1 and sum(total[:2]) > 0 and all(p["completed"] for p in parts),
        "selection": None,
        "counts": counts(*total),
        "empty_reason": None,
        "parts": out_parts,
    }
    with open(report_path, "w", encoding="utf-8") as f:
        json.dump(report, f)
    return code or (0 if report["completed"] and not total[1] else 1)


if __name__ == "__main__":
    sys.exit(main())
