#!/usr/bin/env python3
"""TK-955 tick fix: compare a re-extraction of the affected coins (new extract955: dominant tick) with the stored output, and build
the patch. Usage: tickfix955.py check <old_out> <new_out> <patch_dir>   (writes <patch_dir>/meta.jsonl + n/*.npz, prints the check)
                  tickfix955.py apply <old_out> <patch_dir> <backup_dir> (backs up and atomically replaces meta.jsonl + changed n/*.npz)
Rows (hour files) must be byte-equal; per setup every meta key except tick / D / n_norm / g_gcd must be equal; normals of setups whose
tick did not change must be equal."""
import sys, os, json, glob, shutil, hashlib, collections
import numpy as np

KEYS = {"tick", "D", "n_norm", "g_gcd"}
md5 = lambda p: hashlib.md5(open(p, "rb").read()).hexdigest()


def check(old, new, patch):
    O = {(m["sym"], int(m["anchor"])): m for m in map(json.loads, open(f"{old}/meta.jsonl"))}
    N = {(m["sym"], int(m["anchor"])): m for m in map(json.loads, open(f"{new}/meta.jsonl"))}
    c = collections.Counter()
    for f in sorted(glob.glob(f"{new}/h/*/*.tk955")):
        rel = f[len(new) + 3:]
        c["hour files equal" if os.path.exists(f"{old}/h/{rel}") and md5(f) == md5(f"{old}/h/{rel}") else "hour files DIFFER"] += 1
    os.makedirs(f"{patch}/n", exist_ok=True)
    for k, m in N.items():
        o = O[k]
        d = sorted(x for x in set(o) | set(m) if x not in KEYS and o.get(x) != m.get(x))
        c["meta other keys DIFFER" if d else "meta other keys equal"] += 1
        if d:
            print("META DIFF", k, d[:5])
        same = o.get("tick") == m.get("tick")
        c["tick unchanged" if same else "tick changed"] += 1
        fo, fn = f"{old}/n/{k[0]}-{k[1]}.npz", f"{new}/n/{k[0]}-{k[1]}.npz"
        if os.path.exists(fn):
            if same:
                zo, zn = np.load(fo), np.load(fn)
                c["normals equal (tick unchanged)" if all(np.array_equal(zo[x], zn[x]) for x in zo.files) else "normals DIFFER (tick unchanged)"] += 1
            else:
                shutil.copy2(fn, f"{patch}/n/")
        if not same:
            print(f"TICK {k[0]} {k[1]} {o.get('tick')} -> {m.get('tick')} D {o.get('D')} -> {m.get('D')} n_norm {o.get('n_norm')} -> {m.get('n_norm')}")
    with open(f"{patch}/meta.jsonl", "w") as f:
        for ln in open(f"{old}/meta.jsonl"):
            o = json.loads(ln)
            m = N.get((o["sym"], int(o["anchor"])))
            if m is not None:
                o.update({x: m.get(x) for x in KEYS})
            else:
                o["g_gcd"] = o.get("tick")  # not re-extracted: the gcd tick is the dominant one (scan)
            f.write(json.dumps(o, default=str) + "\n")
    print("CHECK", dict(c))


def apply(old, patch, backup):
    os.makedirs(f"{backup}/n", exist_ok=True)
    shutil.copy2(f"{old}/meta.jsonl", f"{backup}/meta.jsonl")
    for f in glob.glob(f"{patch}/n/*.npz"):
        b = os.path.basename(f)
        if os.path.exists(f"{old}/n/{b}"):
            shutil.copy2(f"{old}/n/{b}", f"{backup}/n/{b}")
        shutil.copy2(f, f"{old}/n/{b}.tmp")
        os.replace(f"{old}/n/{b}.tmp", f"{old}/n/{b}")
    shutil.copy2(f"{patch}/meta.jsonl", f"{old}/meta.jsonl.tmp")
    os.replace(f"{old}/meta.jsonl.tmp", f"{old}/meta.jsonl")
    print("APPLIED", len(glob.glob(f"{patch}/n/*.npz")), "normals + meta.jsonl; backup", backup)


if __name__ == "__main__":
    {"check": check, "apply": apply}[sys.argv[1]](*sys.argv[2:])
