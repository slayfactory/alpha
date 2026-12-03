#!/usr/bin/env python3
"""TK-850 (PS-1147): build the variants file of the batch from the STORED lines of TK-813 / TK-814 / TK-847 + ` nc24=190000`, record sources and the diff.
Runs on srv (stdlib). Output: <out>/var.txt (ids: base, r2, J2, J5, J6, V2, V3, V11 and `<id>_p1` = same line + ` p=1`, the п. 44 reference column), <out>/source.md.
STOP (exit 1) if a stored line is not byte-identical across all its stored copies or differs from the PS-1147 / card definition."""
import sys

OUT = sys.argv[1] if len(sys.argv) > 1 else "/data/p42-tk850"
NC = " nc24=190000"
R2 = "tf=30 k=2 d=0.8 n_bounce=2 tau=0.2 e=0.3 e2=0.05 natr_min=0.4 t1h=0.6 t24=20 fw=30 fx=240"
LB = R2 + " pl=1 pz=1 jk=1 jg=10 ja=480 jx=3 jd=1.5"
# PS-1147 / TK-813 / TK-814 definitions (cards): J2 = Lb; J5 = J2 jt=3; J6 = J2 jt=5; V2 = Lb jv=70; V3 = Lb jv=100; V11 = V5 + jq=67, V5 = Lb jv=70 jx=1
DEF = {"R2": R2, "J2": LB, "J5": LB + " jt=3", "J6": LB + " jt=5", "V2": LB + " jv=70", "V3": LB + " jv=100", "V11": LB + " jv=70 jx=1 jq=67"}
W6 = ["m01", "m02", "m03", "m04", "m05", "m06"]
SRC = {  # label -> list of stored files (every copy must be identical)
    "R2": ["/data/p42-tk813/dev/variants-%s.txt" % w for w in W6] + ["/data/p42-tk847/var.txt:x4_t0_p3"],
    "J2": ["/data/p42-tk813/dev/variants-%s.txt" % w for w in W6], "J5": ["/data/p42-tk813/dev/variants-%s.txt" % w for w in W6],
    "J6": ["/data/p42-tk813/dev/variants-%s.txt" % w for w in W6],
    "V2": ["/data/p42-tk814/dev/variants-%s.txt" % w for w in W6] + ["/data/p42-tk814/conf/variants-%s.txt" % w for w in ("wa", "n1", "n2")],
    "V3": ["/data/p42-tk814/dev/variants-%s.txt" % w for w in W6] + ["/data/p42-tk814/conf/variants-%s.txt" % w for w in ("wa", "n1", "n2")],
    "V11": ["/data/p42-tk814/dev/variants-%s.txt" % w for w in W6] + ["/data/p42-tk814/conf/variants-%s.txt" % w for w in ("wa", "n1", "n2")],
}


def stored(spec, lab):
    path, _, ident = spec.partition(":")
    for ln in open(path, encoding="utf-8").read().splitlines():
        a, _, rest = ln.partition(" ")
        if a == (ident or lab):
            return rest
    return None


bad, rows, lines = [], [], {}
for lab, specs in SRC.items():
    got = {}
    for sp in specs:
        got.setdefault(stored(sp, lab), []).append(sp)
    if len(got) != 1 or None in got:
        bad.append(f"{lab}: stored copies differ: {[(k, v[:1]) for k, v in got.items()]}")
        continue
    line = next(iter(got))
    if line != DEF[lab]:
        bad.append(f"{lab}: stored line != definition\n  stored {line}\n  def    {DEF[lab]}")
        continue
    lines[lab] = line
    rows.append((lab, specs[0], len(specs), line))
# base = TK-847 x4_t190_p3 stored line
b190 = stored("/data/p42-tk847/var.txt:x4_t190_p3", "")
if b190 != R2 + NC:
    bad.append(f"base: stored x4_t190_p3 != R2 + nc24: {b190}")
if bad:
    print("STOP\n" + "\n".join(bad))
    sys.exit(1)
ids = [("base", R2 + NC), ("r2", R2)] + [(lab, lines[lab] + NC) for lab in ("J2", "J5", "J6", "V2", "V3", "V11")]
with open(f"{OUT}/var.txt", "w", encoding="utf-8") as f:
    for i, k in ids:
        f.write(f"{i} {k}\n")
    for i, k in ids:
        f.write(f"{i}_p1 {k} p=1\n")
md = ["| id | stored source (first of N identical copies) | copies | new line = stored + ` nc24=190000` (byte diff) |", "|---|---|---|---|"]
for lab, sp, n, line in rows:
    if lab == "R2":
        continue
    new = dict(ids)[lab]
    md.append(f"| {lab} | {sp} | {n} | {'only ` nc24=190000` appended' if new == line + NC else 'DIFFERENT'} |")
md.append(f"| base | /data/p42-tk847/var.txt:x4_t190_p3 | 1 | identical to R2 + ` nc24=190000` (the TK-847 line itself) |")
md.append(f"| r2 | /data/p42-tk847/var.txt:x4_t0_p3 + 6 TK-813 dev files | 7 | identical, no nc24 (reference R2) |")
open(f"{OUT}/source.md", "w", encoding="utf-8").write("\n".join(md) + "\n")
print("\n".join(md))
