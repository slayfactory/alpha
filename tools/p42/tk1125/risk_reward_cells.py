"""TK-1125, exits tied to the risk (kb/task/TK-1125/risk-reward-keys.md): the cell files, glue only.

usage (on srv): python3 risk_reward_cells.py <out dir>
writes cells-rr-p{0,250,500,750}.tsv + cells-rr.names (NOT a registered run) and cells-gate.tsv (the two gates, phase 0).
The templates are the stored rows: E1 of the blow entry and 4034 of the two-set run, one per phase (the MACD offset `mo` differs).
"""
import sys

BLOW = "/data/tk1125/blow-entry/cells-prereg-p%d.tsv"
SITE = "/data/tk1125/two-set/cells-p%d.tsv"
DROP = ("ihs", "sr", "sg", "sp", "mf", "ms", "mg", "mx", "mr")
MACD1 = "mx=1;mr=P;mf=6;ms=52;mg=21"
MACD2 = "mx=1;mr=P;mf=12;ms=104;mg=42"
FIXED = (0.3, 0.5, 0.7, 1.0, 1.5, 2.0)
BY_MOVE = (0.1, 0.15, 0.25, 0.35)
KS = (1.0, 1.5, 2.0, 3.0)
KS2 = (1.5, 2.0)  # the second MACD: the file is above 250 cells
CAP = {"blow": 4.0, "site": 2.0}  # the widest target, % (owner: «но таких сделок не бывает»)
LED_STOPS = (0.5, 0.7, 1.0, 1.5)
LADDERS = ("", "1:0", "0.7:-0.3,1:0,1.5:0.7,2.5:1.5")


def template(path, cell):
    rows = [l.rstrip("\n").split("\t") for l in open(path)]
    return rows[0], next(r for r in rows[1:] if r[0] == str(cell))


def plain(base, extra_drop=()):
    head, *keys = base.split(";")
    return ";".join([head] + [k for k in keys if k.split("=")[0] not in DROP + extra_drop])


def stops(entry, k):
    """(name, keys) of every stop whose target k x R stays inside the cap."""
    cap = CAP[entry]
    for s in FIXED:
        if k * s <= cap + 1e-9:
            yield "s%g" % s, "ihs=%g;sr=a;sg=0" % s
    for f in BY_MOVE:
        yield "f%g" % f, "rs=%g;rsh=%g" % (f, int(cap / k * 1000) / 1000)


def cells():
    out = []  # (entry, name, keys)
    for entry in ("blow", "site"):
        for form, macd, ks, tag in (("t", MACD1, KS, "t"), ("m", MACD1, KS, "m"), ("r", MACD1, KS, "r1"),
                                    ("h", MACD1, KS, "h1"), ("r", MACD2, KS2, "r2"), ("h", MACD2, KS2, "h2")):
            for k in ks:
                for sname, skeys in stops(entry, k):
                    for q in (1, 2) if k == 2.0 and form in "tr" else (1,):
                        out.append((entry, "%s-%s-k%g-q%d" % (tag, sname, k, q),
                                    "%s;%s;rx=%s;rt=%g;rq=%d" % (macd, skeys, form, k, q)))
        out.append((entry, "witness-s5-k2-t", "%s;ihs=5;sr=a;sg=0;rx=t;rt=2;rq=1" % MACD1))
        for macd, mt in ((MACD1, 1), (MACD2, 2)):
            for s in LED_STOPS:
                for wi, w in enumerate(LADDERS):
                    for n3 in (0, 3):
                        for rp in (0.0, 0.5):
                            keys = "%s;ihs=%g;sr=a;sg=0;rx=s;rq=1" % (macd, s)
                            keys += (";rw=" + w if w else "") + (";rn3=%d" % n3 if n3 else "")
                            keys += ";rp=%g" % rp if rp else ""
                            out.append((entry, "s%d-s%g-w%d-n%d-p%g" % (mt, s, wi, n3, rp), keys))
    return out


def base_of(entry, row):
    if entry == "blow":
        return plain(row[2])
    # the first rung only of the site's ladder: one limit
    return plain(row[2], ("ln",)) + ";ln=1"


def row_of(head, tmpl, cid, group, name, base):
    r = list(tmpl)
    r[head.index("cell")], r[head.index("group")] = str(cid), group
    r[head.index("base")] = r[head.index("canon")] = base
    r[head.index("name")] = name
    return r


def write(path, head, rows):
    open(path, "w", newline="").write("".join("\t".join(r) + "\n" for r in [head] + rows))


def main(out):
    listed = cells()
    for ph in (0, 250, 500, 750):
        head, blow = template(BLOW % ph, 0)
        head_s, site = template(SITE % ph, 4034)
        assert head == head_s, "the two templates have different columns"
        t = {"blow": blow, "site": site}
        rows = [row_of(head, t[e], i, "rr:" + e, "%s-%s" % (e, n), base_of(e, t[e]) + ";" + keys)
                for i, (e, n, keys) in enumerate(listed)]
        write("%s/cells-rr-p%d.tsv" % (out, ph), head, rows)
        if ph == 0:
            # gate a: the stored cells as they are; gate b: a target out of reach = the stop alone (mk=p at 100 %)
            gate = [template(SITE % ph, c)[1] for c in (4000, 4030, 4034)]
            n = 9000
            for e, tm in (("blow", blow), ("site", site)):
                b = plain(tm[2], ("np", "ln")) + (";ln=1" if e == "site" else "") + ";np=0;ihs=5;sr=a;sg=0;"
                for name, keys in (("rr", MACD1 + ";rx=t;rt=20"), ("own", MACD1 + ";mk=p;mp=100")):
                    gate.append(row_of(head, tm, n, "gate:" + e, "%s-%s" % (e, name), b + keys))
                    n += 1
            write(out + "/cells-gate.tsv", head, gate)
    open(out + "/cells-rr.names", "w", newline="").write("".join("%d\t%s-%s\n" % (i, e, n) for i, (e, n, _) in enumerate(listed)))
    print("cells", len(listed), {e: sum(1 for c in listed if c[0] == e) for e in ("blow", "site")})


if __name__ == "__main__":
    main(sys.argv[1])
