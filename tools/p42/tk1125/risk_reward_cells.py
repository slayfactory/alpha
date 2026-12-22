"""TK-1125, exits tied to the risk (kb/task/TK-1125/risk-reward-keys.md): the cell files, glue only.

usage (on srv): python3 risk_reward_cells.py <out dir>
writes cells-rr-p{0,250,500,750}.tsv + cells-rr.names (NOT a registered run) and cells-gate.tsv (the gates, phase 0).
The templates are the stored rows: E1 of the blow entry and 4034 of the two-set run, one per phase (the MACD offset `mo` differs);
the block «base» is the stored rows of the blow-entry protocol, taken as they are (no `rx`).
"""
import sys

BLOW = "/data/tk1125/blow-entry/cells-prereg-p%d.tsv"
SITE = "/data/tk1125/two-set/cells-p%d.tsv"
DROP = ("ihs", "sr", "sg", "sp", "mf", "ms", "mg", "mx", "mr")
MACD1 = "mx=1;mr=P;mf=6;ms=52;mg=21"
MACD2 = "mx=1;mr=P;mf=12;ms=104;mg=42"
MACD_NAME = {MACD1: "6/52/21", MACD2: "12/104/42"}
FIXED = (0.3, 0.5, 0.7, 1.0, 1.5, 2.0)
BY_MOVE = (0.15, 0.25)
BASE_STOPS = (0.3, 0.5, 0.7, 1.0, 1.5, 2.0, 5.0)  # form b; 5 % is a control row
KS = (1.0, 1.5, 2.0, 3.0)
CAP = {"blow": 4.0, "site": 2.0}  # the widest target, % (owner: «но таких сделок не бывает»)
LED_STOPS = (0.5, 0.7, 1.0, 1.5)
LADDERS = ("", "1:0", "0.7:-0.3,1:0,1.5:0.7,2.5:1.5")
DEFAULT_RW = "0.5:-0.5,1:0,2:1,3:2"
KD_TWINS = ("s2-s1-w0-n0-p0", "b2-s1", "t-s1-k2-q1")
# the block «base», rows of the blow-entry cells by id: the protocol's «117» is E14, cell 17 (the 6/52/21 MACD alone, no stop)
BASE_ROWS = ((17, "E14"), (102, "E2-ns"), (104, "E3-ns"), (111, "E8-ns"), (112, "E9-ns"), (116, "E13-ns"), (0, "E1"))


def rows_of(path):
    rows = [l.rstrip("\n").split("\t") for l in open(path)]
    return rows[0], {r[0]: r for r in rows[1:]}


def plain(base, extra_drop=()):
    head, *keys = base.split(";")
    return ";".join([head] + [k for k in keys if k.split("=")[0] not in DROP + extra_drop])


def stops(entry, k):
    """(name, keys, plain text) of every stop whose target k x R stays inside the cap."""
    cap = CAP[entry]
    for s in FIXED:
        if k * s <= cap + 1e-9:
            yield "s%g" % s, "ihs=%g;sr=a;sg=0" % s, "%g%%" % s
    for f in BY_MOVE:
        hi = int(cap / k * 1000) / 1000
        yield "f%g" % f, "rs=%g;rsh=%g" % (f, hi), "%g x move, 0.3..%g%%" % (f, hi)


def cell(entry, name, keys, form, stop, k="-", macd=MACD1, steps="-"):
    return {"entry": entry, "name": name, "keys": keys, "form": form, "stop": stop, "k": k, "macd": MACD_NAME[macd], "steps": steps}


def cells():
    out = []
    for entry in ("blow", "site"):
        # the cut to 300 rows (card): r / h on the blow entry only and with 6/52/21 only; the site entry's s without rn3 / rp
        forms = (("t", "t"), ("m", "m")) + ((("r", "r1"), ("h", "h1")) if entry == "blow" else ())
        for form, tag in forms:
            macd = MACD1
            for k in KS:
                for sname, skeys, stext in stops(entry, k):
                    out.append(cell(entry, "%s-%s-k%g-q1" % (tag, sname, k), "%s;%s;rx=%s;rt=%g;rq=1" % (macd, skeys, form, k),
                                    form, stext, "%g" % k, macd))
        out.append(cell(entry, "witness-s5-k2-t", "%s;ihs=5;sr=a;sg=0;rx=t;rt=2;rq=1" % MACD1, "t", "5%", "2"))
        for macd, mt in ((MACD1, 1), (MACD2, 2)):
            for s in BASE_STOPS:
                out.append(cell(entry, "b%d-s%g" % (mt, s), "%s;ihs=%g;sr=a;sg=0;rx=b;rq=1" % (macd, s), "b", "%g%%" % s, macd=macd))
            for s in LED_STOPS:
                for wi, w in enumerate(LADDERS):
                    for n3, rp in ((0, 0.0), (0, 0.5), (3, 0.0)) if entry == "blow" else ((0, 0.0),):
                        keys = "%s;ihs=%g;sr=a;sg=0;rx=s;rq=1" % (macd, s)
                        keys += (";rw=" + w if w else "") + (";rn3=%d" % n3 if n3 else "")
                        keys += ";rp=%g" % rp if rp else ""
                        steps = "rw=%s rn3=%d rp=%g" % (w or DEFAULT_RW, n3, rp)
                        out.append(cell(entry, "s%d-s%g-w%d-n%d-p%g" % (mt, s, wi, n3, rp), keys, "s", "%g%%" % s, macd=macd, steps=steps))
    # the distance rule beside three rows of the site entry (critic, distance reading): the twins with kd=1;kw=e
    site = {c["name"]: c for c in out if c["entry"] == "site"}
    for name in KD_TWINS:
        c = site[name]
        out.append(dict(c, name=name + "-kd", keys=c["keys"] + ";kd=1;kw=e", steps=("" if c["steps"] == "-" else c["steps"] + " ") + "kd=1 kw=e"))
    return out


def base_of(entry, row):
    if entry == "blow":
        return plain(row[2])
    # the first rung only of the site's ladder: one limit
    return plain(row[2], ("ln",)) + ";ln=1"


def row_of(head, tmpl, cid, group, name, base=None):
    r = list(tmpl)
    r[head.index("cell")], r[head.index("group")], r[head.index("name")] = str(cid), group, name
    if base is not None:
        r[head.index("base")] = r[head.index("canon")] = base
    return r


def without(row, key):
    return ";".join(k for k in row[2].split(";") if k.split("=")[0] != key)


def write(path, head, rows):
    open(path, "w", newline="").write("".join("\t".join(r) + "\n" for r in [head] + rows))


def main(out):
    listed = cells()
    assert len(listed) <= 300, len(listed)
    assert len({(c["entry"], c["name"]) for c in listed}) == len(listed)
    for ph in (0, 250, 500, 750):
        head, blow = rows_of(BLOW % ph)
        head_s, site = rows_of(SITE % ph)
        assert head == head_s, "the two templates have different columns"
        t = {"blow": blow["0"], "site": site["4034"]}
        rows = [row_of(head, t[c["entry"]], i, "rr:" + c["entry"], "%s-%s" % (c["entry"], c["name"]),
                       base_of(c["entry"], t[c["entry"]]) + ";" + c["keys"]) for i, c in enumerate(listed)]
        rows += [row_of(head, blow[str(cid)], len(listed) + j, "base", "base-" + name) for j, (cid, name) in enumerate(BASE_ROWS)]
        write("%s/cells-rr-p%d.tsv" % (out, ph), head, rows)
        if ph == 0:
            write(out + "/cells-gate.tsv", head, gate_rows(head, t, blow, site, listed))
    names = ["cell\tname\tentry\tform\tstop\tK\tmacd\tsteps"]
    names += ["%d\t%s-%s\t%s\t%s\t%s\t%s\t%s\t%s" % (i, c["entry"], c["name"], c["entry"], c["form"], c["stop"], c["k"], c["macd"], c["steps"])
              for i, c in enumerate(listed)]
    names += ["%d\tbase-%s\tblow\t(no rx)\tsee the row\t-\tsee the row\t-" % (len(listed) + j, n) for j, (_, n) in enumerate(BASE_ROWS)]
    open(out + "/cells-rr.names", "w", newline="").write("\n".join(names) + "\n")
    count = {e: sum(1 for c in listed if c["entry"] == e) for e in ("blow", "site")}
    print("cells", len(listed), count, "forms", {f: sum(1 for c in listed if c["form"] == f) for f in "tmrhsb"}, "base", len(BASE_ROWS))


def gate_rows(head, t, blow, site, listed):
    """a: stored cells as they are. b: rx=b (rq off) against the same cell without rx. c: a target out of reach against the engine's own
    mk=p at 100 %. p: pairs of s / b with the same entry and rq. q: rq=2 against the _2q rows of rq=1. base: E14 with and without fc."""
    gate = [site[c] for c in ("4000", "4030", "4034")]
    n = [9000]

    def add(e, name, keys):
        base = plain(t[e][2], ("ln",)) + (";ln=1" if e == "site" else "") + ";" + keys
        gate.append(row_of(head, t[e], n[0], "gate:" + e, "%s-%s" % (e, name), base))
        n[0] += 1

    for e in ("blow", "site"):
        for name, keys in (("rr", MACD1 + ";ihs=5;sr=a;sg=0;rx=t;rt=20"), ("own", MACD1 + ";ihs=5;sr=a;sg=0;mk=p;mp=100")):
            add(e, "c-" + name, keys)
        for macd, s in ((MACD1, 5), (MACD2, 1), (MACD1, 0.5)):
            stop = "%s;ihs=%g;sr=a;sg=0" % (macd, s)
            add(e, "b-%s-s%g-rx" % (MACD_NAME[macd], s), stop + ";rx=b")
            add(e, "b-%s-s%g-own" % (MACD_NAME[macd], s), stop)
        names = {c["name"]: c["keys"] for c in listed if c["entry"] == e}
        for name in ("s2-s1-w0-n0-p0", "b2-s1", "t-s1-k2-q1", "t-s1.5-k2-q1" if e == "blow" else "t-s1-k1-q1"):
            if name in names:
                add(e, "p-" + name, names[name])
                add(e, "q-" + name, names[name].replace("rq=1", "rq=2"))
    for name in KD_TWINS:
        add("site", "p-" + name + "-kd", next(c["keys"] for c in listed if c["entry"] == "site" and c["name"] == name + "-kd"))
    e14 = blow["17"]
    gate.append(row_of(head, e14, n[0], "base", "base-E14"))
    gate.append(row_of(head, e14, n[0] + 1, "base", "base-E14-nofc", without(e14, "fc")))
    others = [(cid, name) for cid, name in BASE_ROWS if cid != 17]
    gate += [row_of(head, blow[str(cid)], n[0] + 2 + j, "base", "base-" + name) for j, (cid, name) in enumerate(others)]
    return gate


if __name__ == "__main__":
    main(sys.argv[1])
