#!/usr/bin/env python3
"""Check the fixture pack without an agstd binary.

Runs every setup twice in fresh temp roots, checks recorded ids and the
resulting trees match, that case.toml keys are known, and that every
placeholder and file source resolves.  Usage: validate.py [case-dir-substring]
"""
import hashlib
import json
import os
import re
import shutil
import subprocess
import sys
import tempfile
import tomllib

PACK = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
KEYS = {"description", "program", "args", "cwd", "env", "exit", "stdout", "stderr",
        "stdout_prefix", "stderr_prefix", "stdout_json", "changes", "files", "modes", "setup",
        "stdout_json_ignore", "result_json", "result_json_ignore", "check_result_digest",
        "needs_network", "needs_large_install"}
PROGRAMS = {"agstd", "git", "sh"}
POINTER = re.compile(r"^(/([^/~]|~[01]|\*)+)+$")
DURATION = re.compile(r"\b\d+(\.\d+)?\s*ms\b|\bduration\b|\belapsed\b")
PLACEHOLDER = re.compile(r"\{\{([A-Za-z0-9_-]+)(:7)?\}\}")


SLOTS = "home/" + ("Library/Caches" if sys.platform == "darwin" else ".cache") + "/agstd/slots"


FACTS = os.path.join(os.path.dirname(SLOTS), "facts")


def run_setup(case_dir, setup_name="setup.sh"):
    root = tempfile.mkdtemp(prefix="agstd-fx-")
    os.makedirs(os.path.join(root, "repo"))
    os.makedirs(os.path.join(root, SLOTS))
    os.makedirs(os.path.join(root, FACTS))
    os.makedirs(os.path.join(root, "tmp"))
    open(os.path.join(root, "home", ".gitconfig"), "w").close()
    env = {k: v for k, v in os.environ.items() if not k.startswith("GIT_")}
    env.pop("XDG_CACHE_HOME", None)
    env.update(TMPDIR=os.path.join(root, "tmp"), HOME=os.path.join(root, "home"), GIT_CONFIG_GLOBAL=os.path.join(root, "home", ".gitconfig"),
               GIT_CONFIG_NOSYSTEM="1", TZ="UTC", LC_ALL="C", FIXTURE_ROOT=root,
               FIXTURE_IDS=os.path.join(root, "ids"), FIXTURE_CASE=case_dir, FIXTURE_PACK=PACK)
    open(env["FIXTURE_IDS"], "w").close()
    p = subprocess.run(["bash", os.path.join(case_dir, setup_name)], cwd=os.path.join(root, "repo"),
                       env=env, capture_output=True, text=True)
    return root, p


def snapshot(root):
    h = hashlib.sha256()
    for dirpath, dirnames, filenames in os.walk(root):
        rel = os.path.relpath(dirpath, root)
        private = rel.split(os.sep)[0] in ("home", "tmp")
        if private:
            h.update(rel.encode() + b"\0")
        dirnames.sort()
        if not private and ".git" in dirnames:
            dirnames.remove(".git")
        if rel == SLOTS:
            dirnames[:] = [d for d in dirnames if not (
                re.fullmatch(r"[0-9a-f]{16}(?:\.stamps)?", d)
                and not os.path.islink(os.path.join(dirpath, d)))]
        links = [d for d in dirnames if os.path.islink(os.path.join(dirpath, d))]
        for f in sorted(filenames + links):
            if (not private and f == ".git") or (rel, f) in ((".", "ids"), ("home", ".gitconfig")):
                continue
            p = os.path.join(dirpath, f)
            if (((rel == SLOTS and re.fullmatch(r"[0-9a-f]{16}\.lock", f))
                 or (rel == FACTS and re.fullmatch(r"[0-9a-f]{16}", f)))
                    and os.path.isfile(p) and not os.path.islink(p)):
                continue
            st = os.lstat(p)
            h.update(os.path.join(rel, f).encode() + b"\0" + oct(st.st_mode).encode())
            if os.path.islink(p):
                h.update(os.readlink(p).encode())
            elif os.path.isfile(p):
                h.update(open(p, "rb").read())
    repo = os.path.join(root, "repo")
    if os.path.isdir(os.path.join(repo, ".git")) or os.path.isfile(os.path.join(repo, ".git")):
        refs = subprocess.run(["git", "for-each-ref", "--format=%(refname) %(objectname)"], cwd=repo,
                              capture_output=True, text=True).stdout
        head = subprocess.run(["git", "rev-parse", "-q", "--verify", "HEAD"], cwd=repo, capture_output=True, text=True).stdout
        staged = subprocess.run(["git", "ls-files", "-s"], cwd=repo, capture_output=True, text=True).stdout
        h.update((refs + head + staged).encode())
    return h.hexdigest()


def read_ids(root):
    ids = {}
    for line in open(os.path.join(root, "ids")):
        name, sha = line.rstrip("\n").split(" ", 1)
        if name in ids and ids[name] != sha:
            raise ValueError(f"id {name} recorded twice with different values")
        ids[name] = sha
    return ids


def texts(case):
    for k in ("stdout", "stderr", "stdout_prefix", "stderr_prefix", "stdout_json"):
        if k in case:
            yield k, case[k]
    for i, a in enumerate(case.get("args", [])):
        yield f"args[{i}]", a
    for k, v in case.get("env", {}).items():
        yield f"env.{k}", v
    for k, v in case.get("result_json", {}).items():
        yield f"result_json.{k}", v


def check_case(case_dir, errors):
    name = os.path.relpath(case_dir, PACK)
    try:
        case = tomllib.load(open(os.path.join(case_dir, "case.toml"), "rb"))
    except Exception as e:
        errors.append(f"{name}: case.toml: {e}")
        return
    unknown = set(case) - KEYS
    if unknown:
        errors.append(f"{name}: unknown keys {sorted(unknown)}")
    for req in ("description", "args", "exit"):
        if req not in case:
            errors.append(f"{name}: missing {req}")
    if "stdout" in case and "stdout_prefix" in case or "stdout_json" in case and ("stdout" in case or "stdout_prefix" in case):
        errors.append(f"{name}: more than one stdout form")
    if "stdout_json" in case:
        try:
            json.loads(case["stdout_json"])
        except Exception as e:
            errors.append(f"{name}: stdout_json is not JSON: {e}")
    if case.get("program", "agstd") not in PROGRAMS:
        errors.append(f"{name}: unknown program {case.get('program')}")
    for key in ("stdout_json_ignore",):
        for ptr in case.get(key, []):
            if not POINTER.match(ptr):
                errors.append(f"{name}: bad JSON pointer {ptr} in {key}")
    if "stdout_json_ignore" in case and "stdout_json" not in case:
        errors.append(f"{name}: stdout_json_ignore without stdout_json")
    for path, text in case.get("result_json", {}).items():
        try:
            json.loads(text)
        except Exception as e:
            errors.append(f"{name}: result_json {path} is not JSON: {e}")
    for path, ptrs in case.get("result_json_ignore", {}).items():
        if path not in case.get("result_json", {}):
            errors.append(f"{name}: result_json_ignore {path} has no result_json")
        for ptr in ptrs:
            if not POINTER.match(ptr):
                errors.append(f"{name}: bad JSON pointer {ptr} in result_json_ignore")
    if case.get("check_result_digest") and "stdout_json" not in case and "result_json" not in case:
        errors.append(f"{name}: check_result_digest needs stdout_json or result_json")
    networked = bool(case.get("needs_network") or case.get("needs_large_install"))
    in_network = os.path.relpath(case_dir, PACK).split(os.sep)[0] == "network"
    if networked != in_network:
        errors.append(f"{name}: needs_network/needs_large_install cases, and only those, live in network/")
    for k in ("stdout", "stderr"):
        if k in case and DURATION.search(case[k]):
            errors.append(f"{name}: {k} holds a duration")
    setup = case.get("setup", "setup.sh")
    if setup.startswith("@pack/"):
        setup_path = os.path.join(PACK, setup[6:])
    else:
        setup_path = os.path.join(case_dir, setup)
    if not os.path.isfile(setup_path):
        errors.append(f"{name}: no {setup}")
        return
    if networked and not os.environ.get("AGSTD_FX_NETWORK"):
        return {}
    results = []
    for _ in range(2):
        root, p = run_setup(case_dir, os.path.relpath(setup_path, case_dir))
        if p.returncode != 0:
            errors.append(f"{name}: setup failed ({p.returncode}): {p.stderr.strip()[-400:]}")
            shutil.rmtree(root, ignore_errors=True)
            return
        try:
            results.append((read_ids(root), snapshot(root)))
        except ValueError as e:
            errors.append(f"{name}: {e}")
        shutil.rmtree(root, ignore_errors=True)
    if len(results) == 2 and results[0] != results[1]:
        errors.append(f"{name}: setup is not deterministic")
    ids = results[0][0] if results else {}
    for k, v in texts(case):
        for m in PLACEHOLDER.finditer(v):
            if m.group(1) not in ids:
                errors.append(f"{name}: {k} uses unknown id {m.group(1)}")
    for path, src in case.get("files", {}).items():
        if src == "@absent":
            continue
        full = os.path.join(PACK, src[6:]) if src.startswith("@pack/") else os.path.join(case_dir, src)
        if not os.path.isfile(full):
            errors.append(f"{name}: files source {src} missing")
        else:
            for m in PLACEHOLDER.finditer(open(full, errors="replace").read()):
                if m.group(1) not in ids:
                    errors.append(f"{name}: {src} uses unknown id {m.group(1)}")
    return ids


def check_table(errors):
    path = os.path.join(PACK, "commit-msg", "table.toml")
    if not os.path.isfile(path):
        return 0
    t = tomllib.load(open(path, "rb"))
    seen = set()
    for row in t["rows"]:
        for k in ("name", "message", "hook_exit", "verify_exit", "changelog"):
            if k not in row:
                errors.append(f"table row {row.get('name')}: missing {k}")
        if row.get("name") in seen:
            errors.append(f"table: duplicate row {row['name']}")
        seen.add(row.get("name"))
        if row.get("hook_exit") == 1 and not row.get("hook_stderr"):
            errors.append(f"table row {row['name']}: hook_exit 1 needs hook_stderr")
    return len(t["rows"])


def main():
    flt = sys.argv[1] if len(sys.argv) > 1 else ""
    errors = []
    n = 0
    for dirpath, dirnames, filenames in sorted(os.walk(PACK)):
        dirnames.sort()
        if "case.toml" in filenames and flt in dirpath:
            n += 1
            check_case(dirpath, errors)
    rows = check_table(errors)
    for e in errors:
        print("ERROR", e)
    print(f"{n} cases, {rows} table rows, {len(errors)} errors")
    sys.exit(1 if errors else 0)


if __name__ == "__main__":
    main()
