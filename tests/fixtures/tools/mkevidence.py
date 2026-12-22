#!/usr/bin/env python3
"""Assemble a lane evidence file from the facts lane.sh wrote, optionally tampered.

  mkevidence.py <facts-dir> <out-file> <mutation>

<facts-dir> holds the Git-made facts and patches (written by lane.sh with the
exact commands the spec names).  <mutation> is `none` or a name listed in
MUTATIONS; a mutation edits the finished object, so every hash it leaves alone
stays honest.
"""
import json
import os
import sys


def read(d, name):
    with open(os.path.join(d, name), encoding="utf-8") as f:
        return f.read()


def build(d):
    a1, a2 = read(d, "a1.patch"), read(d, "a2.patch")
    return {
        "schema": "agstd-lane-evidence/v1",
        "mode": "sequential_test_first",
        "spec_path": read(d, "spec_path").strip(),
        "spec_sha": read(d, "spec_sha").strip(),
        "original_base_sha": read(d, "base0").strip(),
        "current_base_sha": read(d, "base0").strip(),
        "baseline_run": {"command": "sh tools/run-tests.sh", "exit_code": int(read(d, "baseline.rc")),
                         "passed": 0, "failed": 0, "skipped": 0},
        "attempts": [
            {"attempt": 1, "author": "fixture", "correction_reason": None, "test_patch": a1,
             "test_patch_sha256": read(d, "a1.sha").strip(), "test_patch_files": ["tests/greet.sh"],
             "selected_ids": ["tests/greet.sh"], "failing_ids": [], "command": "sh tools/run-tests.sh",
             "exit_code": int(read(d, "a1.rc")), "failure_classification": "setup_error",
             "failure_summary": "The test ran a script that does not exist, so nothing was asserted."},
            {"attempt": 2, "author": "fixture",
             "correction_reason": "The first test named src/gret.sh; it now names src/greet.sh.",
             "test_patch": a2, "test_patch_sha256": read(d, "a2.sha").strip(),
             "test_patch_files": ["tests/greet.sh"], "selected_ids": ["tests/greet.sh"],
             "failing_ids": ["tests/greet.sh"], "command": "sh tools/run-tests.sh",
             "exit_code": int(read(d, "a2.rc")), "failure_classification": "assertion_failure",
             "failure_summary": "src/greet.sh printed 'hello'; the test expected 'hello, world'."},
        ],
        "candidate_comparison": {
            "final_patch_sha256": read(d, "final.sha").strip(),
            "matches_last_attempt": False,
            "post_failure_test_changes": [
                *([{"path": "tests/header.txt", "reason": "Updated the header example."}] if os.path.exists("tests/header.txt") else []),
                {"path": "tests/greet-twice.sh", "reason": "Added a second case after the failing run."},
                {"path": "tests/greet.sh", "reason": "Added an assertion on the exit status."},
            ],
        },
        "prompts_used": ["lane@v0.2.0"],
    }


def drop(o, *path):
    for p in path[:-1]:
        o = o[p]
    del o[path[-1]]


def mut_inconsistent(name, e, d):
    a = e["attempts"]
    cc = e["candidate_comparison"]
    if name == "spec-sha":
        e["spec_sha"] = "1" * len(e["spec_sha"])
    elif name == "current-base":
        e["current_base_sha"] = read(d, "spec_commit").strip()
    elif name == "original-not-ancestor":
        e["original_base_sha"] = read(d, "spec_commit").strip()
    elif name == "attempt-numbering":
        a[1]["attempt"] = 3
    elif name == "attempt1-correction":
        a[0]["correction_reason"] = "An unneeded correction."
    elif name == "later-without-correction":
        a[1]["correction_reason"] = ""
    elif name == "patch-hash":
        a[0]["test_patch"] += "# tampered\n"
    elif name == "last-not-assertion":
        a[1]["failure_classification"] = "setup_error"
    elif name == "last-exit-zero":
        a[1]["exit_code"] = 0
    elif name == "failing-empty":
        a[1]["failing_ids"] = []
    elif name == "failing-outside-selected":
        a[1]["failing_ids"] = ["tests/other.sh"]
    elif name == "baseline-nonzero":
        e["baseline_run"]["exit_code"] = 1
    elif name == "final-hash":
        cc["final_patch_sha256"] = "0" * 64
    elif name == "matches-wrong":
        cc["matches_last_attempt"] = True
    elif name == "post-changes-wrong":
        cc["post_failure_test_changes"] = cc["post_failure_test_changes"][1:]
    elif name == "prompt-version":
        e["prompts_used"] = ["lane@v0.3.0"]
    else:
        return False
    return True


def mut_malformed(name, e):
    if name == "wrong-schema":
        e["schema"] = "agstd-lane-evidence/v0"
    elif name == "wrong-mode":
        e["mode"] = "interactive"
    elif name == "missing-field":
        drop(e, "baseline_run")
    elif name == "missing-attempt-field":
        drop(e, "attempts", 1, "failing_ids")
    elif name == "mistyped-field":
        e["attempts"][0]["attempt"] = "1"
    elif name == "no-lane-prompt":
        e["prompts_used"] = []
    else:
        return False
    return True


INCONSISTENT = ["spec-sha", "current-base", "original-not-ancestor", "attempt-numbering", "attempt1-correction",
                "later-without-correction", "patch-hash", "last-not-assertion", "last-exit-zero", "failing-empty",
                "failing-outside-selected", "baseline-nonzero", "final-hash", "matches-wrong", "post-changes-wrong",
                "prompt-version"]
MALFORMED = ["wrong-schema", "wrong-mode", "missing-field", "missing-attempt-field", "mistyped-field", "no-lane-prompt"]
MUTATIONS = INCONSISTENT + MALFORMED + ["none", "adapted", "plus", "not-json"]


def main():
    d, out, mutation = sys.argv[1:4]
    if mutation not in MUTATIONS:
        sys.exit(f"unknown mutation {mutation}")
    if mutation == "not-json":
        text = "this is not JSON\n"
    else:
        e = build(d)
        if mutation == "adapted":
            e["prompts_used"] = ["lane@v0.2.0+skill:local@r3"]
        elif mutation == "plus":
            e["prompts_used"] = ["lane@v0.2.0+skill:local+tool@1.2.0+build5"]
        elif mutation != "none" and not (mut_inconsistent(mutation, e, d) or mut_malformed(mutation, e)):
            sys.exit(f"unhandled mutation {mutation}")
        text = json.dumps(e, indent=2, ensure_ascii=False) + "\n"
    os.makedirs(os.path.dirname(out), exist_ok=True)
    with open(out, "w", encoding="utf-8") as f:
        f.write(text)


if __name__ == "__main__":
    main()
