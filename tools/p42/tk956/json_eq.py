#!/usr/bin/env python3
"""TK-956: exact comparison of two read_s1 read.json files (old serial bootstrap vs threaded, critic note e08b32cc4). Prints EQUAL or the
differing paths (first 50); exit 1 on a difference.   python3 json_eq.py <old.json> <new.json>"""
import json
import sys


def walk(a, b, p, out):
    if type(a) is not type(b):
        out.append(f"{p}: type {type(a).__name__} vs {type(b).__name__}")
    elif isinstance(a, dict):
        for k in sorted(set(a) | set(b), key=str):
            if k not in a or k not in b:
                out.append(f"{p}.{k}: missing in {'old' if k not in a else 'new'}")
            else:
                walk(a[k], b[k], f"{p}.{k}", out)
    elif isinstance(a, list):
        if len(a) != len(b):
            out.append(f"{p}: len {len(a)} vs {len(b)}")
        for i, (x, y) in enumerate(zip(a, b)):
            walk(x, y, f"{p}[{i}]", out)
    elif a != b and not (a != a and b != b):  # NaN == NaN here
        out.append(f"{p}: {a!r} vs {b!r}")


if __name__ == "__main__":
    out = []
    walk(json.load(open(sys.argv[1])), json.load(open(sys.argv[2])), "", out)
    ci = [d for d in out if "ci" in d.lower()]
    print("EQUAL" if not out else f"DIFF {len(out)} paths ({len(ci)} CI paths)", *out[:50], sep="\n")
    sys.exit(1 if out else 0)
