#!/usr/bin/env python3
"""Export cases without their expected results, for independent readers.

Usage: blind.py <out-dir> [case-dir-substring ...]

Writes <out-dir>/pack (helpers, starter tree, rules files), one numbered
directory per case under <out-dir>/cases holding its setup and a
question.toml (program, args, cwd, env), and <out-dir>/KEY.toml mapping each
number back to its case.  Give readers `pack` and `cases` only; KEY.toml and
this pack's case.toml files hold the answers.  Numbers are shuffled with a
fixed seed so order and names say nothing about the expected outcome.
"""
import json
import os
import random
import shutil
import sys
import tomllib

PACK = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
SHARED = ("tools/lib.sh", "tools/lane.sh", "tools/mkevidence.py", "tools/mkresult.py", "starter", "rules")
QUESTION_KEYS = ("program", "args", "cwd", "env")


def toml_value(value):
    if isinstance(value, dict):
        return "{ " + ", ".join(f"{k} = {toml_value(v)}" for k, v in value.items()) + " }"
    return json.dumps(value)


def question(fields):
    return "".join(f"{k} = {toml_value(v)}\n" for k, v in fields.items())


def case_dirs(filters):
    found = []
    for group in sorted(os.listdir(PACK)):
        base = os.path.join(PACK, group)
        if not os.path.isdir(base) or group in ("tools", "starter", "rules"):
            continue
        for name in sorted(os.listdir(base)):
            path = os.path.join(base, name)
            if os.path.isfile(os.path.join(path, "case.toml")):
                rel = f"{group}/{name}"
                if not filters or any(f in rel for f in filters):
                    found.append(rel)
    return found


def export_case(rel, dest):
    src = os.path.join(PACK, rel)
    with open(os.path.join(src, "case.toml"), "rb") as handle:
        case = tomllib.load(handle)
    answers = {v for v in case.get("files", {}).values() if not v.startswith("@")}
    os.makedirs(dest)
    for name in sorted(os.listdir(src)):
        if name == "case.toml" or name in answers:
            continue
        item = os.path.join(src, name)
        if os.path.isdir(item):
            shutil.copytree(item, os.path.join(dest, name), symlinks=True)
        else:
            shutil.copy2(item, os.path.join(dest, name), follow_symlinks=False)
    setup = case.get("setup", "setup.sh")
    if setup.startswith("@pack/"):
        shutil.copy2(os.path.join(PACK, setup[len("@pack/"):]), os.path.join(dest, "setup.sh"))
    fields = {"program": "agstd", "cwd": "repo"}
    fields.update({k: case[k] for k in QUESTION_KEYS if k in case})
    with open(os.path.join(dest, "question.toml"), "w") as handle:
        handle.write(question(fields))


def export_row(row, dest):
    os.makedirs(dest)
    shutil.copy2(os.path.join(PACK, "commit-msg", "setup.sh"), os.path.join(dest, "setup.sh"))
    with open(os.path.join(dest, "msg"), "wb") as handle:
        handle.write(row["message"].encode())
    with open(os.path.join(dest, "question.toml"), "w") as handle:
        handle.write(question({"program": "agstd", "args": ["hook", "commit-msg", "../msg"], "cwd": "repo"}))
        handle.write('note = "Copy msg to R/msg first. Also say what verify and the changelog do with this stored message."\n')


def main():
    if len(sys.argv) < 2:
        sys.exit(__doc__)
    out, filters = sys.argv[1], sys.argv[2:]
    if os.path.exists(out):
        sys.exit(f"{out} exists; give a new directory")
    items = [("case", rel) for rel in case_dirs(filters)]
    with open(os.path.join(PACK, "commit-msg", "table.toml"), "rb") as handle:
        rows = tomllib.load(handle)["rows"]
    for row in rows:
        rel = f"commit-msg/table:{row['name']}"
        if not filters or any(f in rel for f in filters):
            items.append(("row", row))
    random.Random(20261219).shuffle(items)
    for shared in SHARED:
        src, dst = os.path.join(PACK, shared), os.path.join(out, "pack", shared)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        if os.path.isdir(src):
            shutil.copytree(src, dst, symlinks=True)
        else:
            shutil.copy2(src, dst)
    key = []
    for number, (kind, item) in enumerate(items, 1):
        dest = os.path.join(out, "cases", f"{number:03d}")
        if kind == "case":
            export_case(item, dest)
            key.append(f'"{number:03d}" = {json.dumps(item)}\n')
        else:
            export_row(item, dest)
            key.append(f'"{number:03d}" = {json.dumps("commit-msg/table:" + item["name"])}\n')
    with open(os.path.join(out, "KEY.toml"), "w") as handle:
        handle.writelines(key)
    print(f"{len(items)} items in {out}; keep KEY.toml from the readers")


if __name__ == "__main__":
    main()
