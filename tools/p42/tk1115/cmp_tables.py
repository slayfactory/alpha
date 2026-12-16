#!/usr/bin/env python3
"""TK-1115 part X (copied from /data/tk1115x/cmp_tables.py): byte / field compare of two table directories (xtable.bin + xtable.json). usage: cmp_tables.py <A dir> <B dir>. The struct layouts are those of table.rs v1: a layout change needs this file updated."""
import hashlib, json, struct, sys, os
A, B = sys.argv[1], sys.argv[2]
SIG = [("sig_ms","<q",0),("lp","<q",8),("unit_tp","<q",16),("unit_tr","<q",24),("ref_net","<d",32),("ref_exit_ms","<q",40),("level","<I",48),("lot_lo","<I",52),
       ("kid","<I",56),("ent_day","<i",60),("sym","<H",64),("flags","<H",66),("ref_kind","<B",68),("pad","<3s",69)]
LOT = [("present","<B",0),("imm","<B",1),("eod","<B",2),("pre","<B",3),("entry_ms","<q",4),("p0","<q",12),("e","<q",20),("trig_ms","<q",28),("last_ms","<q",36),
       ("last_p","<q",44),("tick_lo","<I",52),("tick_hi","<I",56),("fund_lo","<I",60),("fund_hi","<I",64)]
TICK = [("seq","<I",0),("kind","<B",4),("ms","<q",8),("p","<q",16),("xseq","<I",24),("pad","<I",28),("xms","<q",32),("xp","<q",40)]
FUND = [("ms","<q",0),("rate_e8","<q",8),("mark","<q",16)]
def md5(p):
    return hashlib.md5(open(p, "rb").read()).hexdigest() if os.path.exists(p) else "(absent)"
names = sorted(set(os.listdir(A)) | set(os.listdir(B)))
eq_all = True
for n in names:
    a, b = md5(A + "/" + n), md5(B + "/" + n)
    print("%-34s %s %s %s" % (n, a, b, "EQUAL" if a == b else "DIFFERENT"))
    eq_all &= a == b
print("files: %d, equal: %s" % (len(names), eq_all))
ja, jb = json.load(open(A + "/xtable.json")), json.load(open(B + "/xtable.json"))
dk = [k for k in sorted(set(ja) | set(jb)) if ja.get(k) != jb.get(k)]
print("xtable.json keys differing:", dk if dk else "none")
for k in dk:
    if k not in ("syms",):
        print("   ", k, "A=", str(ja.get(k))[:200], "| B=", str(jb.get(k))[:200])
da, db = open(A + "/xtable.bin", "rb").read(), open(B + "/xtable.bin", "rb").read()
ha, hb = struct.unpack_from("<5I", da, 4), struct.unpack_from("<5I", db, 4)
print("header (ver,n_sig,n_lot,n_tick,n_fund) A", ha, "B", hb, " bytes", len(da), len(db))
secs = [("SIG", 72, 1, SIG), ("LOT", 68, 2, LOT), ("TICK", 48, 3, TICK), ("FUND", 24, 4, FUND)]
oa = ob = 24
for name, sz, hi, fields in secs:
    na, nb = ha[hi], hb[hi]
    sa, sb = da[oa:oa + sz * na], db[ob:ob + sz * nb]
    oa += sz * na; ob += sz * nb
    if sa == sb:
        print("%-5s rows %d / %d  bytes EQUAL" % (name, na, nb)); continue
    n = min(na, nb); cnt = {}; first = {}
    for i in range(n):
        ra, rb = sa[i*sz:(i+1)*sz], sb[i*sz:(i+1)*sz]
        if ra == rb: continue
        for f, fm, off in fields:
            w = struct.calcsize(fm)
            if ra[off:off+w] != rb[off:off+w]:
                cnt[f] = cnt.get(f, 0) + 1
                first.setdefault(f, (i, struct.unpack_from(fm, ra, off), struct.unpack_from(fm, rb, off)))
    nd = sum(1 for i in range(n) if sa[i*sz:(i+1)*sz] != sb[i*sz:(i+1)*sz])
    print("%-5s rows %d / %d  DIFFERENT: rows differing positionally %d of %d" % (name, na, nb, nd, n))
    for f, c in sorted(cnt.items(), key=lambda kv: first[kv[0]][0]):
        print("    field %-12s rows differing %6d   first row %d  A=%s B=%s" % (f, c, first[f][0], str(first[f][1])[:60], str(first[f][2])[:60]))
