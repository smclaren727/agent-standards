import contextlib
import io
import json
import os
from pathlib import Path
import runpy
import sys
import tempfile
from unittest.mock import patch

main = runpy.run_path(str(Path(__file__).resolve().parents[3] / "tools/cargo-suite.py"))["main"]
header = "     Running tests/fixtures_pack.rs (target/debug/deps/fixtures_pack-abc123)\n"
body = """running 2 tests
test json::parse ... ok
test fixture_pack ... ok
test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
"""
failure = body.replace("parse ... ok", "parse ... FAILED")
summary = "0 of 3 failed (2 cases, 1 table rows): 0 setup failed, 0 harness errors, 0 result mismatches; 0 skipped\n"


def replay(transcript, evidence):
    with tempfile.TemporaryDirectory() as tmp:
        report = Path(tmp) / "suite.json"
        env = dict(AGSTD_SUITE_REPORT=str(report), CARGO_TARGET_DIR=tmp)
        with patch.dict(os.environ, env), patch("subprocess.Popen") as cargo:
            proc = cargo.return_value
            proc.stdout = io.StringIO(transcript)

            def finish():
                if evidence:
                    (Path(tmp) / "fixture-report.txt").write_text(summary)
                return 0

            proc.wait.side_effect = finish
            with contextlib.redirect_stderr(io.StringIO()):
                code = main()
            return code, json.loads(report.read_text())


errors = []
for label, transcript, evidence, complete, expected in [
    ("normal", header + body, True, True, (4, 0)),
    ("no headers", body, False, False, None),
    ("sibling failure", header + failure.replace("ok. 2 passed; 0", "FAILED. 1 passed; 1"), True, True, (3, 1)),
    ("binary", "     Running target/debug/deps/fixtures_pack-abc123\n" + body, True, True, (4, 0)),
    ("duplicate", (header + body) * 2, True, False, None),
    ("disagreement", header + failure, True, False, None),
    ("missing wrapper", header + body.replace("fixture_pack", "other"), True, False, None),
    ("two wrappers", header + body.replace("json::parse", "fixture_pack"), True, False, None),
    ("missing report", header + body, False, False, None),
]:
    code, report = replay(transcript, evidence)
    if "--show" in sys.argv:
        print(label, json.dumps(report))
    counts = report["counts"]
    if (report["completed"] != complete or code != int(not complete or bool(counts["failed"]))
            or (expected and (counts["passed"], counts["failed"]) != expected)
            or (len(report["parts"]) == 1
                and report["parts"][0]["completed"] != complete)):
        errors.append(label)
if errors:
    sys.exit("unexpected reports: " + ", ".join(errors))
