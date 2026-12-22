#!/usr/bin/env python3
"""Build an agstd-verify-result/v1 file from real Git ids, without the agstd binary.

Used by setups that need a saved result (verify --check-result cases).
The result is the one `agstd verify` would write for a passing run of the
repository's HEAD, from the repository's own agstd.toml: ids, tree, ancestry and
config digest are read from Git; suite commands run to collect their reports and other checks are recorded as passing.

  mkresult.py --repo DIR (--base REV | --root) --out FILE
              [--kind K] [--pr-title T] [--set /json/pointer=<json>]...
              [--tamper /json/pointer=<json>]...

--set edits are applied before result_digest is computed; --tamper edits are
applied after, so the saved digest no longer matches.  result_digest is the
SHA-256 of the RFC 8785 canonical form of the result without that key
(sorted keys, no whitespace, integers only), written as sha256:<hex>.
"""
import argparse
import hashlib
import json
import os
import platform
import re
import subprocess
import tempfile
import tomllib

HEADER = re.compile(r"^(feat|fix|docs|style|refactor|perf|test|build|ci|chore|revert)(\([A-Za-z0-9._/-]+\))?(!)?: (\S.*)$")


def git(repo, *args):
    return subprocess.run(["git", "-C", repo, *args], capture_output=True, text=True, check=True).stdout


def canonical(value):
    """RFC 8785 for the value space used here: objects, arrays, strings, integers, booleans, null."""
    if isinstance(value, float):
        raise ValueError("floats are not allowed in a result")
    return json.dumps(value, sort_keys=True, separators=(",", ":"), ensure_ascii=False)


def digest(result):
    body = {k: v for k, v in result.items() if k != "result_digest"}
    return "sha256:" + hashlib.sha256(canonical(body).encode("utf-8")).hexdigest()


def host():
    system = platform.system()
    arch = platform.machine()
    fam = {"Darwin": "macos", "Linux": "linux"}[system]
    arch = {"arm64": "arm64", "aarch64": "arm64", "x86_64": "x86_64", "amd64": "x86_64"}[arch]
    return f"{fam}-{arch}"


def entry(name, group="static", kind="check", host_="any", status="pass", exit_code=0, error=None):
    return {"name": name, "group": group, "kind": kind, "host": host_, "status": status,
            "exit_code": exit_code, "duration_ms": 0, "confinement": "unconfined",
            "suite_report": None, "error": error}


def build(repo, base, root, kind, pr_title):
    head = git(repo, "rev-parse", "HEAD").strip()
    tree = git(repo, "rev-parse", "HEAD^{tree}").strip()
    cfg_bytes = subprocess.run(["git", "-C", repo, "show", "HEAD:agstd.toml"], capture_output=True, check=True).stdout
    cfg = tomllib.loads(cfg_bytes.decode())
    if root:
        base_sha, merge_base, rng = None, None, ["rev-list", "--reverse", "HEAD"]
    else:
        base_sha = git(repo, "rev-parse", base + "^{commit}").strip()
        merge_base = git(repo, "merge-base", base_sha, head).strip()
        rng = ["rev-list", "--reverse", f"{base_sha}..{head}"]
    commits = git(repo, *rng).split()
    headers = []
    for sha in commits:
        subject = git(repo, "log", "-1", "--format=%s", sha).rstrip("\n")
        m = HEADER.match(subject)
        headers.append({"sha": sha, "header": subject, "valid": bool(m), "breaking": bool(m and m.group(3))})
    if kind is None:
        main = subprocess.run(["git", "-C", repo, "rev-parse", "-q", "--verify", f"refs/heads/{cfg['trunk']}"],
                              capture_output=True, text=True).stdout.strip()
        kind = "root_commit" if root else ("landed_commit" if main == head else "branch_head")
    checks = [entry("core")]
    for c in cfg.get("checks", []):
        check = entry(c["name"], c["group"], c["kind"], c.get("host", "any"))
        if c["kind"] == "suite":
            with tempfile.TemporaryDirectory(dir=os.path.abspath(repo)) as tmp:
                report = os.path.join(tmp, "report.json")
                subprocess.run(c["cmd"], cwd=os.path.join(repo, c.get("dir", ".")),
                               env=dict(os.environ, AGSTD_SUITE_REPORT=report),
                               stdout=subprocess.DEVNULL, check=True)
                with open(report, encoding="utf-8") as f:
                    check["suite_report"] = json.load(f)
        checks.append(check)
    pol = cfg.get("tests_policy", {})
    for n in ("suite_presence", "acceptance_presence"):
        e = entry(n)
        e["exit_code"] = None
        e["confinement"] = None
        checks.append(e)
    git_version = git(repo, "--version").split()[2]
    result = {
        "schema": "agstd-verify-result/v1",
        "agstd_version": "v0.2.0",
        "agstd_build": "unknown",
        "status": "pass",
        "coverage_claim": "full",
        "error": None,
        "candidate": {"kind": kind, "sha": head, "tree": tree, "base_sha": base_sha,
                      "base_is_ancestor": None if root else True, "merge_base_sha": merge_base,
                      "range_commits": len(commits), "pr_title": pr_title,
                      "config_digest": "sha256:" + hashlib.sha256(cfg_bytes).hexdigest()},
        "environment": {"host": host(), "hooks": {"proves_hooks_ran": False},
                        "tool_versions": {"git": git_version}, "outside_inputs": []},
        "checks": checks,
        "commit_headers": {"valid": all(h["valid"] for h in headers), "commits": headers,
                           "pr_title_valid": None, "breaking_preserved": None},
        "loosening": {"schema": "agstd-loosening/v1", "base": base_sha, "candidate": head,
                      "previous_config": "absent" if root else "present", "items": []},
        "exceptions": [],
        "prompts_used": [],
        "test_first_evidence": {"mode": "not_applicable", "reason": "no_spec_build"},
    }
    return result


def set_pointer(doc, pointer, value):
    parts = [p.replace("~1", "/").replace("~0", "~") for p in pointer.split("/")[1:]]
    cur = doc
    for p in parts[:-1]:
        cur = cur[int(p)] if isinstance(cur, list) else cur[p]
    last = parts[-1]
    if isinstance(cur, list):
        cur[int(last)] = value
    else:
        cur[last] = value


def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", required=True)
    g = ap.add_mutually_exclusive_group(required=True)
    g.add_argument("--base")
    g.add_argument("--root", action="store_true")
    ap.add_argument("--out", required=True)
    ap.add_argument("--kind")
    ap.add_argument("--pr-title")
    ap.add_argument("--set", action="append", default=[])
    ap.add_argument("--tamper", action="append", default=[])
    a = ap.parse_args()
    result = build(a.repo, a.base, a.root, a.kind, a.pr_title)
    for s in a.set:
        ptr, _, val = s.partition("=")
        set_pointer(result, ptr, json.loads(val))
    result["result_digest"] = digest(result)
    for s in a.tamper:
        ptr, _, val = s.partition("=")
        set_pointer(result, ptr, json.loads(val))
    with open(a.out, "w") as f:
        json.dump(result, f, indent=2, ensure_ascii=False)
        f.write("\n")


if __name__ == "__main__":
    main()
