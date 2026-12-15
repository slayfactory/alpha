#!/usr/bin/env python3
"""TK-1112 part B: every box of the masked run (`<out>/mask/dump`) against the boxes of the N separate runs (`<out>/sep-<id>/dump`), byte for byte.

A separate run's variant id is `e * P + rest`; in the run over entry configs (the axis `en` first, in the order of the entries file) it is `e * N * P + k * P + rest`, k = the line of the
config in the file. P (the portfolio variants of one config as written) comes from the run.json of the first separate run: (variants + invalid_variants) / exit configs.
usage: mask_equal.py <out dir> <entries file>
"""
import glob, json, os, sys

REC = 112


def recs(d):
    out = []
    for f in sorted(glob.glob(os.path.join(d, "dump", "dump-*.bin"))):
        b = open(f, "rb").read()
        assert len(b) % REC == 0, f
        out += [b[i:i + REC] for i in range(0, len(b), REC)]
    return out


def main():
    out, ent = sys.argv[1], sys.argv[2]
    ids = [l.split()[0] for l in open(ent) if l.strip() and not l.lstrip().startswith("#")]
    n = len(ids)
    js = json.load(open(os.path.join(out, "sep-" + ids[0], "run.json")))
    e_count = round(js["exit_configs_per_s"] * js["wall_s"])
    p = (js["variants"] + js["invalid_variants"]) // e_count
    want = []
    for k, i in enumerate(ids):
        for r in recs(os.path.join(out, "sep-" + i)):
            rid = int.from_bytes(r[:8], "little")
            mid = (rid // p) * n * p + k * p + rid % p
            want.append(mid.to_bytes(8, "little") + r[8:])
    got = recs(os.path.join(out, "mask"))
    want.sort()
    got.sort()
    print(f"mask_equal: N={n} P={p} exit configs={e_count}; boxes: separate {len(want)}, mask {len(got)}")
    if want == got:
        print("mask_equal: EQUAL, every box byte for byte")
        return 0
    bad = sum(1 for a, b in zip(want, got) if a != b)
    print(f"mask_equal: DIFFERENT, {bad} of {min(len(want), len(got))} paired records differ")
    return 1


if __name__ == "__main__":
    sys.exit(main())
