#!/usr/bin/env python3
"""TK-1107 wave 2C reader: the P-SIG dump (phase-1 signals of the K0N base with their filter stages) -> R12, R13, W-13, R10 as md tables by year and month, counts only.

  srv: /data/tk592/venv/bin/python -I p2c_read.py <run root = .../s2c/run> <out dir> --lib /data/tk1107c/code/lib [--sigcache /data/p42-sigcache] [--symcounts symcounts.tsv]

Inputs (engine files of the dump campaign, per window w and cell c): `<w>/<c>/short-sigsx.csv` (one row per phase-1 signal, P42_SIGSX), `short-trades.csv`, `meta.json`, `<w>/ftab-live.csv`
(n60, nc24 count, h3, s0004, h3n per signal key) and the signal cache `.sg` records (the `nxt` field; matched to the dump rows by the multiset of (ms, level, dist)).
Cells: x_e25_cn = K0N + e (the base, stage «K0»: phase 1 with nc24 = 190 000, the night filter s0004 acts after it with fu = 1), k5n_e25 = K5N + e (+ H3), raw = the same phase 1 with nc24 = 0 and no filter,
lxD / lxW / lxP = level sources (yesterday high / low, last UTC week, volume-profile centre) with the base filters.
Ownership: a row belongs to the window that owns its SIGNAL day (ev_tape.WINDOWS; the 17th bucket = the 27 days 14.11-10.12.2026 = n1 + fwd, «seen, used up»); the 1C reader owns trades by ENTRY day:
both counts are printed (check lines). Hour = hour of day GMT+4 of the signal time (the engine's night rule: UTC + 4 h, 00..03 skipped). First-come (fc) = TK-983 rule as ev_tape.load_cell (the one deposit).
Money (R13 only, traded rows): engine net x 5 on 2 500 $ -> % of the deposit = net x 5 / 25. No mean, no median: counts and sums by bins.
"""
import argparse
import bisect
import csv
import json
import os
import struct
import sys
from collections import Counter, defaultdict

ap = argparse.ArgumentParser()
ap.add_argument("run")
ap.add_argument("out")
ap.add_argument("--lib", default=None)
ap.add_argument("--sigcache", default=None)
ap.add_argument("--symcounts", default=None)
A_ = ap.parse_args()
if A_.lib:
    sys.path.insert(0, A_.lib)
import ev_tape as T  # noqa: E402

DAY_MS, HOUR_MS = 86_400_000, 3_600_000
LAST_DAY, U_HI = "2026-11-13", "2026-12-10"
MAIN_W = ("y08", "y09", "y10", "y11", "y12", "m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc")
U_W = ("n1", "fwd")
MONTHS = ["2025-08", "2025-09", "2025-10", "2025-11", "2025-12"] + [f"2026-{m:02d}" for m in range(1, 12)]
U = "17th"
BUCKETS = MONTHS + [U]
NC24_MIN = 190000
CELLS = ("x_e25_cn", "k5n_e25", "raw", "lxD", "lxW", "lxP")
FAMILY = {"lxD": "D (yesterday high / low)", "lxW": "W (last UTC week)", "lxP": "P (volume-profile centre)"}
os.makedirs(A_.out, exist_ok=True)


def own(w):
    t0, lo, hi = T.WINDOWS[w]
    if w == "fwd":
        lo, hi = "2026-11-25", U_HI
    return T.ms_of(t0), lo, hi


def bucket(day):
    return day[:7] if day <= LAST_DAY else U


def hour4(a):
    return ((a % DAY_MS) + 4 * HOUR_MS) // HOUR_MS % 24


def num(x):
    return f"{x:,}".replace(",", " ") if isinstance(x, int) else x


# ---------------------------------------------------------------- loading
def load_sigsx(w, c):
    b, lo, hi = own(w)
    p = f"{A_.run}/{w}/{c}/short-sigsx.csv"
    rows, out_of = [], 0
    for r in csv.DictReader(open(p, encoding="utf-8")):
        ms = int(r["sig_ms"])
        a = b + ms
        d = T.day_str(a)
        if not (lo <= d <= hi):
            out_of += 1
            continue
        rows.append(dict(w=w, sym=r["sym"], level=int(r["level"]), rel=ms, a=a, day=d, bk=bucket(d), hr=hour4(a), dist=int(r["dist_e8"]), born=int(r["born"]), end=int(r["end"]),
                         nm=len([x for x in r["members"].split("|") if x]), lp=int(r["level_px_e8"])))
    return rows, out_of


def load_trades(w, c):
    """-> rows owned by the signal day; also the count owned by the entry day (the 1C rule)."""
    b, lo, hi = own(w)
    p = f"{A_.run}/{w}/{c}/short-trades.csv"
    by_sig, by_ent = [], 0
    for r in csv.DictReader(open(p, encoding="utf-8")):
        ms = int(r["sig_ms"])
        a = b + ms
        ent, ext = b + int(r["entry_ms"]), b + int(r["exit_ms"])
        ds, de = T.day_str(a), T.day_str(ent)
        forced = w == "fwd" and r["kind"] == "forced"
        if lo <= de <= hi and not (forced and de > T.FWD_FORCED_AFTER):
            by_ent += 1
        if not (lo <= ds <= hi) or (forced and ds > T.FWD_FORCED_AFTER):
            continue
        pnl = float(r["net"]) * 5
        by_sig.append(dict(w=w, sym=r["sym"], level=int(r["level"]), rel=ms, a=a, ent=ent, ext=ext, day=ds, bk=bucket(ds), hr=hour4(a), kind=r["kind"], pnl=pnl,
                           cl="stop" if r["kind"] == "stop" else "win" if pnl > 0 else "small"))
    return by_sig, by_ent


def first_come(rows):
    rows.sort(key=lambda r: (r["ent"], r["sym"]))
    busy, holder = -1, None
    for r in rows:
        r["fc"] = int(r["ent"] >= busy)
        if r["fc"]:
            busy, holder = r["ext"], r
        else:
            r["holder"] = holder
    return rows


def load_entryrej(w):
    d = {}
    p = f"{A_.run}/{w}/x_e25_cn/short-entryrej.csv"
    if os.path.exists(p):
        for r in csv.DictReader(open(p, encoding="utf-8")):
            d[(r["sym"], int(r["level"]), int(r["sig_ms"]))] = r["why"]
    return d


def load_ftab(w):
    d = {}
    p = f"{A_.run}/{w}/ftab-live.csv"
    for r in csv.DictReader(open(p, encoding="utf-8")):
        d[(r["sym"], int(r["sig_ms"]))] = r
    return d


def sg_decode(path):
    import zstandard
    buf = open(path, "rb").read()
    if buf[:4] != b"SG42":
        return None
    n = struct.unpack_from("<I", buf, 8)[0]
    raw_len = struct.unpack_from("<I", buf, 52)[0]
    raw = zstandard.ZstdDecompressor().decompress(buf[60:], max_output_size=raw_len)
    out = []
    for i in range(n):
        o = i * 53
        ms, sym = struct.unpack_from("<qH", raw, o)
        level, dist, t, day, idx, lp, far = struct.unpack_from("<IIIHIqq", raw, o + 10)
        nxt = struct.unpack_from("<q", raw, o + 45)[0]
        out.append((ms, level, dist, lp, nxt))
    return out


def sg_index(cache_dir):
    """{frozenset-key: records} of every .sg file: key = sorted tuple of (ms, level, dist)."""
    idx = {}
    for fn in os.listdir(cache_dir):
        if fn.endswith(".sg"):
            rec = sg_decode(os.path.join(cache_dir, fn))
            if rec:
                idx[tuple(sorted((r[0], r[1], r[2]) for r in rec))] = rec
    return idx


# ---------------------------------------------------------------- tables
def md(title, header, rows, note=""):
    out = [f"### {title}", ""]
    if note:
        out += [note, ""]
    out.append("| " + " | ".join(header) + " |")
    out.append("|" + "|".join("---" for _ in header) + "|")
    for r in rows:
        out.append("| " + " | ".join(str(x) for x in r) + " |")
    out.append("")
    return "\n".join(out)


def by_year_rows(per, cols):
    """per: {bucket: [counts]} -> rows month + 2025 / 2026 / 16 buckets / 17th (sums)."""
    rows = []
    z = lambda: [0] * cols  # noqa: E731
    s25, s26 = z(), z()
    for m in MONTHS:
        v = per.get(m, z())
        rows.append([m] + [num(x) for x in v])
        tgt = s25 if m.startswith("2025") else s26
        for i, x in enumerate(v):
            tgt[i] += x
    tot = [a + b for a, b in zip(s25, s26)]
    u = per.get(U, z())
    rows.insert(5, ["**2025 sum (5 buckets)**"] + [f"**{num(x)}**" for x in s25])
    rows.append(["**2026 sum (11 buckets)**"] + [f"**{num(x)}**" for x in s26])
    rows.append(["**16 buckets sum**"] + [f"**{num(x)}**" for x in tot])
    rows.append(["17th, 14.11-10.12 (seen, used up)"] + [num(x) for x in u])
    return rows, s25, s26, tot, u


def main():
    W = MAIN_W + U_W
    sg_idx = sg_index(A_.sigcache) if A_.sigcache else {}
    S, TR, META, FT, CHK = {}, {}, {}, {}, []
    OUTSIDE = Counter()
    for w in W:
        for c in CELLS:
            rows, oo = load_sigsx(w, c)
            S[(w, c)] = rows
            OUTSIDE[c] += oo
            TR[(w, c)] = load_trades(w, c)
            META[(w, c)] = json.load(open(f"{A_.run}/{w}/{c}/meta.json", encoding="utf-8"))["short"]
        FT[w] = load_ftab(w)

    # ---- nxt from the signal cache (the dump proper): match each dump (w, cell) to its .sg file by the multiset of (ms, level, dist)
    nxt_hit = Counter()
    for (w, c), rows in S.items():
        b = own(w)[0]
        if not sg_idx:
            break
        allrows, _ = load_sigsx_all(w, c)
        key = tuple(sorted((r[0], r[1], r[2]) for r in allrows))
        rec = sg_idx.get(key)
        if rec is None:
            nxt_hit[(c, "no .sg file")] += 1
            continue
        nxt_hit[(c, "matched")] += 1
        dd = {(r[0], r[1], r[2]): r for r in rec}
        for r in rows:
            q = dd.get((r["rel"], r["level"], r["dist"]))
            if q:
                r["nxt"] = q[4]
                r["lp_c"] = q[3]

    # ---- per-signal records of the base stream (K0N) joined with raw, ftab, trades
    REC = []          # one per raw-or-K0 signal of the pivot levels
    trade0, trade5 = {}, {}
    for w in W:
        for c, store in (("x_e25_cn", trade0), ("k5n_e25", trade5)):
            for r in TR[(w, c)][0]:
                store[(w, r["sym"], r["level"], r["rel"])] = r
    # first-come over the pooled owned rows (K0N and K5N)
    fc0 = first_come([r for w in W for r in TR[(w, "x_e25_cn")][0]])
    fc5 = first_come([r for w in W for r in TR[(w, "k5n_e25")][0]])

    chk_ent = {c: sum(TR[(w, c)][1] for w in MAIN_W) for c in ("x_e25_cn", "k5n_e25")}
    # 1C rule: trades owned by ENTRY day, first-come over them, up to 13.11 (615 / 528 expected)
    def ent_rule(c):
        rows = []
        for w in W:
            b, lo, hi = own(w)
            for r in csv.DictReader(open(f"{A_.run}/{w}/{c}/short-trades.csv", encoding="utf-8")):
                ent = b + int(r["entry_ms"])
                d = T.day_str(ent)
                if not (lo <= d <= hi) or (w == "fwd" and d > T.FWD_FORCED_AFTER and r["kind"] == "forced"):
                    continue
                rows.append(dict(sym=r["sym"], ent=ent, ext=b + int(r["exit_ms"]), day=d))
        n_all = len([x for x in rows if x["day"] <= LAST_DAY])
        first_come(rows)
        return n_all, len([x for x in rows if x["fc"] and x["day"] <= LAST_DAY])
    e0, e5 = ent_rule("x_e25_cn"), ent_rule("k5n_e25")
    n0_sig = (len([r for r in fc0 if r["day"] <= LAST_DAY]), len([r for r in fc0 if r["fc"] and r["day"] <= LAST_DAY]))
    n5_sig = (len([r for r in fc5 if r["day"] <= LAST_DAY]), len([r for r in fc5 if r["fc"] and r["day"] <= LAST_DAY]))
    CHK.append("dump rows outside the owned days of their window (the engine run goes past the owned days; not counted), per cell: " + ", ".join(f"{c} {n}" for c, n in sorted(OUTSIDE.items())))
    CHK.append(f"K0N engine trades / first-come to 13.11: entry-day rule {e0[0]} / {e0[1]} (the plan's 727 is a different object: TK-1040 engine candidates incl. its warm-up windows, `kb/task/TK-1040/data/report40.md:31`; the 615 is reproduced); signal-day rule {n0_sig[0]} / {n0_sig[1]}")
    CHK.append(f"K5N engine trades / first-come to 13.11: entry-day rule {e5[0]} / {e5[1]} (plan 528 first-come); signal-day rule {n5_sig[0]} / {n5_sig[1]}")

    ER = {w: load_entryrej(w) for w in W}
    miss_raw_k0 = miss_k0_raw = 0
    for w in W:
        raw = {(r["sym"], r["level"], r["rel"]): r for r in S[(w, "raw")]}
        k0 = {(r["sym"], r["level"], r["rel"]): r for r in S[(w, "x_e25_cn")]}
        k5 = {(r["sym"], r["level"], r["rel"]): r for r in S[(w, "k5n_e25")]}
        if set(k5) != set(k0):
            CHK.append(f"{w}: K5N dump differs from K0N dump ({len(set(k5) ^ set(k0))} rows)")
        for key in set(raw) | set(k0):
            r = dict(raw.get(key) or k0[key])
            r["in_raw"], r["in_k0"] = key in raw, key in k0
            f = FT[w].get((key[0], key[2]))
            r["nc24n"] = int(float(f["nc24"])) if f and f["nc24"] != "" else None
            r["h3"] = int(float(f["h3"])) if f and f["h3"] != "" else None
            r["n60"] = int(float(f["n60"])) if f and f["n60"] != "" else None
            r["night"] = int(r["hr"] < 4)
            if f and f["s0004"] != "" and int(float(f["s0004"])) != r["night"]:
                CHK.append(f"{w} {key}: s0004 differs from the hour rule")
            r["t0"] = trade0.get((w,) + key)
            r["er"] = ER[w].get(key)
            r["t5"] = trade5.get((w,) + key)
            if r["t0"] and not r["in_k0"]:
                CHK.append(f"{w} {key}: a K0N trade outside the K0N dump")
            nxt_src = k0.get(key) or raw.get(key)
            r["nxt"] = nxt_src.get("nxt")
            REC.append(r)
        miss_raw_k0 += len(set(raw) - set(k0))
        miss_k0_raw += len(set(k0) - set(raw))
    first_ms = {}
    for r in REC:
        if r["in_k0"]:
            k = (r["w"], r["sym"], r["level"])
            first_ms[k] = min(first_ms.get(k, r["a"]), r["a"])
    for r in REC:
        r["repeat"] = bool(r["in_k0"] and r["a"] > first_ms[(r["w"], r["sym"], r["level"])])
    er_cnt = Counter(r["er"] for r in REC if r["in_k0"] and not r["night"] and r["t0"] is None and r["er"] is not None and r["bk"] != U)
    nf = sum(1 for r in REC if r["in_k0"] and r["night"] and not r["repeat"] and r["bk"] != U)
    nr = sum(1 for r in REC if r["in_k0"] and r["night"] and r["repeat"] and r["bk"] != U)
    CHK.append(f"night-removed K0 rows, 16 buckets: {nf} first signals of their level + {nr} repeats; K0N: {n0_sig[0]} engine trades, {n0_sig[0] - n0_sig[1]} refused by the deposit (first-come), {n0_sig[1]} traded; "
               f"the plan's 727 - 615 = 112 is not any of these stages; it is TK-1040's count of engine candidates over extra windows and periods (TK-1056 `protocol-draft.md:89` -> TK-1040 `report40.md:31`, 686 without the warm-up windows y06 / y07, line 33; `TK-1040.md:20`: the candidates are its trades)")
    ovl = sum(1 for r in REC if r["in_k0"] and not r["night"] and r["t0"] is None and r["er"] is not None and r["repeat"] and r["bk"] != U)
    rep_all = sum(1 for r in REC if r["in_k0"] and not r["night"] and r["t0"] is None and r["repeat"] and r["bk"] != U)
    CHK.append(f"overlap of the two refusal classes (16 buckets): {ovl} rows are repeat signals AND refused at entry; they are counted under entry refusal first, so repeats in R12-a are exclusive "
               f"({rep_all - ovl} = {rep_all} repeats - {ovl}); entry refused + exclusive repeats = {sum(1 for r in REC if r['in_k0'] and not r['night'] and r['t0'] is None and r['bk'] != U)} refused rows; psig.csv columns `entry_refusal`, `repeat`, `left_at` recount them")
    CHK.append("entry refused (K0N, after night, 16 buckets) by reason: " + ", ".join(f"{k} {v}" for k, v in sorted(er_cnt.items())))
    CHK.append(f"phase-1 sets: raw rows not in the K0 dump {miss_raw_k0} (= the activity gate), K0 dump rows not in raw {miss_k0_raw}")
    both = [r for r in REC if r["in_raw"] and r["in_k0"]]
    gate_ok = sum(1 for r in REC if r["in_raw"] and r["nc24n"] is not None and (r["nc24n"] >= NC24_MIN) == r["in_k0"])
    gate_all = sum(1 for r in REC if r["in_raw"] and r["nc24n"] is not None)
    CHK.append(f"activity gate re-read from ftab-live nc24 count (>= {NC24_MIN}) agrees with membership of the K0 dump on {gate_ok} of {gate_all} raw rows with a count")

    # ================================================================ R12
    F12 = ["raw", "nc_removed", "k0", "night", "after", "h3", "refused", "x_entry", "x_repeat", "x_other", "t0", "busy", "traded", "t5", "traded5", "lv_k0", "lv_an"]
    per = defaultdict(Counter)
    lv_k0, lv_an = defaultdict(set), defaultdict(set)
    for r in REC:
        v = per[r["bk"]]
        v["raw"] += int(r["in_raw"])
        v["nc_removed"] += int(r["in_raw"] and not r["in_k0"])
        if not r["in_k0"]:
            continue
        v["k0"] += 1
        lv_k0[r["bk"]].add((r["w"], r["sym"], r["level"]))
        if r["night"]:
            v["night"] += 1
            continue
        lv_an[r["bk"]].add((r["w"], r["sym"], r["level"]))
        v["after"] += 1
        v["h3"] += int(bool(r["h3"]))                           # H3 flag on after-night rows (the K5N chain drops them)
        v["refused"] += int(r["t0"] is None)                    # not an engine trade of K0N: refused by the engine portfolio
        if r["t0"] is None:
            v["x_entry"] += int(r["er"] is not None)
            v["x_repeat"] += int(r["er"] is None and r["repeat"])
            v["x_other"] += int(r["er"] is None and not r["repeat"])
        v["t0"] += int(r["t0"] is not None)
        v["busy"] += int(r["t0"] is not None and r["t0"]["fc"] == 0)
        v["traded"] += int(r["t0"] is not None and r["t0"]["fc"] == 1)
        v["t5"] += int(r["t5"] is not None)
        v["traded5"] += int(r["t5"] is not None and r["t5"]["fc"] == 1)
    for k in per:
        per[k]["lv_k0"], per[k]["lv_an"] = len(lv_k0[k]), len(lv_an[k])
    pv = {k: [v[f] for f in F12] for k, v in per.items()}
    hdr = ["bucket", "raw signals (nc24 = 0)", "removed by nc24 gate", "K0 stage (nc24 = 190 000)", "removed by night 00-03", "after night", "of them H3 hot (K5N drops)",
           "refused by engine portfolio", "of them entry refused (beyond / stale / zone)", "of them repeat signal on a used level", "of them other (engine «no outcome», not classified)", "engine trades K0N", "of them deposit busy (refused)", "traded K0N (first-come)", "engine trades K5N", "traded K5N (first-come)",
           "distinct levels at K0 stage", "distinct levels after night"]
    rows, s25, s26, tot, u = by_year_rows(pv, len(F12))
    sc = {}
    if A_.symcounts and os.path.exists(A_.symcounts):
        for ln in open(A_.symcounts):
            a_ = ln.split()
            if len(a_) == 2:
                sc[a_[0]] = int(a_[1])
    month_w = defaultdict(Counter)
    import datetime as dt
    for w in W:
        b, lo, hi = own(w)
        d, e = dt.date.fromisoformat(lo), dt.date.fromisoformat(hi)
        while d <= e:
            month_w[bucket(d.isoformat())][w] += 1
            d += dt.timedelta(days=1)
    coin_rows = []
    act_raw, act_tr = defaultdict(set), defaultdict(set)
    for r in REC:
        if r["in_raw"]:
            act_raw[r["bk"]].add(r["sym"])
        if r["t0"] is not None and r["t0"]["fc"] == 1:
            act_tr[r["bk"]].add(r["sym"])
    for m in BUCKETS:
        ws = month_w[m]
        main_w = ws.most_common(1)[0][0]
        listed = sc.get(main_w)
        trd, e0n = per[m]["traded"], per[m]["t0"]
        coin_rows.append([m if m != U else "17th, 14.11-10.12 (seen, used up)", " + ".join(f"{k}:{v}" for k, v in ws.most_common()), listed if listed else "n/a",
                          len(act_raw[m]), len(act_tr[m]), num(e0n), num(trd),
                          f"{100 * e0n / listed:.2f}" if listed else "n/a", f"{100 * trd / listed:.2f}" if listed else "n/a"])
    o = ["# R12 (P-SIG): where the signals go, by year and month — counts, K0N base (tools/p42/tk1107/p2c_read.py)", "",
         "Every number: «seen, not pre-registered» (измерено, engine fills, 16 monthly buckets 01.08.2025-13.11.2026 + the 17th bucket «seen, used up»); a direction, not a verdict. Counts and sums only.",
         "A signal = one phase-1 candidate row of the pivot levels (a level can signal again after its first signal: the repeat is refused later as «level used up»). Stages: raw (nc24 = 0, no filter) -> nc24 gate "
         "(a coin with fewer than 190 000 prints in the 24 h before is not a candidate) -> night (hour GMT+4 00-03, `fu = 1`: the dropped candidate stays in the stream and uses its level up) -> engine portfolio "
         "(level used up, coin busy, coin / global pause, 3 places, no outcome, entry refused) -> engine trades -> deposit busy (the one deposit: first-come) -> traded.", ""]
    o.append(md("R12-a · stages by bucket (signal day)", hdr, rows))
    o += ["H3 is the K5N line's extra filter (a hot last hour); it is counted on the rows that pass night, K0N does not use it (K5N trades are counted in their own columns). "
          "«Refused by engine portfolio» = after-night rows that are not engine trades of K0N; split by row, reconstructed (not the engine's reason code): the row is in `short-entryrej.csv` (entry refused), else an earlier signal of the same level is in the stream (repeat), else other. «Deposit busy» = engine trades that the first-come rule refuses (K0N: 626 -> 615 here; the plan's 727 -> 615 is not reproduced).", ""]
    o.append(md("R12-b · trades per 100 listed coins by bucket (listed = the symbol list of the window that owns most days of the bucket)",
                ["bucket", "owning windows: days", "listed coins (window list)", "coins with a raw signal", "coins with a traded K0N", "engine trades K0N", "traded K0N", "engine trades per 100 listed", "traded per 100 listed"], coin_rows,
                "The plan prints 7.7 -> 4.0 on a list 390 -> 537: those are 30 / 390 (2025-08) and 21 / 522 (2026-11, calendar month to 30.11) of `kb/task/TK-1001/data/month.csv`, whose `coins` column is the count of coins with a month return from daily prices "
                "(a price on the first and the last day and >= 90 % of the days; `tools/p42/tk1001/tk1001.py`, `period()` and the month.csv writer). It is a different object from the window symbol list used here (482 -> 539), "
                "so the two rates are not comparable; the 2026-11 calendar month is split here into the 2026-11 bucket (13 days, 10 trades) and the 17th bucket (27 days, 21 trades)."))
    cls_ = defaultdict(lambda: defaultdict(lambda: [0, 0.0]))
    for r in REC:
        t = r["t0"]
        if t is not None and t["fc"] == 1:
            cls_[r["bk"]][t["cl"]][0] += 1
            cls_[r["bk"]][t["cl"]][1] += t["pnl"] / 25
    def cell(v):
        return f"{v[0]} · {v[1]:+.2f}"
    drows, tot_ = [], {k: [0, 0.0] for k in ("stop", "small", "win")}
    ys = {"2025": {k: [0, 0.0] for k in tot_}, "2026": {k: [0, 0.0] for k in tot_}}
    for m in BUCKETS:
        c = cls_[m]
        n = sum(c[k][0] for k in tot_)
        net = sum(c[k][1] for k in tot_)
        drows.append([m if m != U else "17th, 14.11-10.12 (seen, used up)", n, cell(c["stop"]), cell(c["small"]), cell(c["win"]), f"{net:+.2f}"])
        if m != U:
            for k in tot_:
                tot_[k][0] += c[k][0]
                tot_[k][1] += c[k][1]
                ys[m[:4]][k][0] += c[k][0]
                ys[m[:4]][k][1] += c[k][1]
    def ysum(lab, d):
        n = sum(d[k][0] for k in d)
        return [f"**{lab}**", f"**{n}**", f"**{cell(d['stop'])}**", f"**{cell(d['small'])}**", f"**{cell(d['win'])}**", f"**{sum(d[k][1] for k in d):+.2f}**"]
    drows.insert(5, ysum("2025 sum (5 buckets)", ys["2025"]))
    drows.insert(17, ysum("2026 sum (11 buckets)", ys["2026"]))
    drows.insert(18, ysum("16 buckets sum", tot_))
    o.append(md("R12-d · the traded K0N (first-come) by bucket: n, and stops / small minuses / wins as n · Σ % of the deposit (engine fills, VIP 3 fee, delay 4 ms, one place, no leverage); the parts of the base, no pooled monthly figure",
                ["bucket", "traded n", "stops n · Σ %", "small minuses n · Σ %", "wins n · Σ %", "net Σ %"], drows))
    o.append("### Checks\n")
    o += [f"- {c}" for c in CHK]
    o.append("")
    nx = [r for r in REC if r["in_k0"] and r.get("nxt") is not None]
    o.append(f"- `nxt` (the next level beyond the broken one, from the signal cache `.sg` records) attached to {len(nx)} of {sum(1 for r in REC if r['in_k0'])} K0 dump rows; "
             f"`.sg` files matched: " + (", ".join(f"{c}: {n}" for (c, k), n in sorted(nxt_hit.items()) if k == "matched") or "none") + "; not matched: " + (", ".join(f"{c}: {n}" for (c, k), n in sorted(nxt_hit.items()) if k != "matched") or "none"))
    # engine refusals per window (meta.json counts; the dump windows)
    rr = []
    for w in W:
        m0 = META[(w, "x_e25_cn")]
        rj = m0["rej_[consumed,busy,coin_pause,global_pause,cap,no_outcome]"]
        er = m0["entry_rej_[beyond,stale]"]
        fl = m0.get("filter_[cands,dropped,no_key,no_value]", [0, 0, 0, 0])
        rr.append([w, m0["signals_total"], fl[1], rj[0], rj[1], rj[2], rj[3], rj[4], rj[5], er[0], er[1], m0["trades"]])
    rr.append(["**sum**"] + [f"**{sum(x[i] for x in rr)}**" for i in range(1, 12)])
    o.append("")
    o.append(md("R12-c · the engine's own refusal counters of the K0N cell by window (meta.json of the dump run; counts of the whole window run, not cut to the owned days)",
                ["window", "signals", "night dropped", "level used up", "coin busy", "coin pause", "global pause", "no place (3)", "no outcome", "entry beyond", "entry stale", "engine trades"], rr,
                "These counters are per engine window, not per month (wa / wb / wc span months); the per-month split above is by row."))
    open(f"{A_.out}/r12-stages.md", "w", encoding="utf-8").write("\n".join(o))

    # ================================================================ R13 hours
    hh = {k: defaultdict(lambda: [0] * 9) for k in ("2025", "2026", U)}

    def hk(bk):
        return U if bk == U else bk[:4]
    for r in REC:
        v = hh[hk(r["bk"])][r["hr"]]
        v[0] += int(r["in_raw"])
        v[1] += int(r["in_k0"])
        if r["in_k0"] and not r["night"]:
            v[2] += 1
        t = r["t0"]
        if t is not None:
            v[3] += 1
            if t["fc"]:
                v[4] += 1
                v[5] += int(t["cl"] == "stop")
                v[6] += int(t["cl"] == "small")
                v[7] += int(t["cl"] == "win")
                v[8] += t["pnl"]
    hrows = []
    for h in range(24):
        row = [f"{h:02d}" + (" night" if h < 4 else ""), f"{(h - 4) % 24:02d}"]
        for k in ("2025", "2026", U):
            v = hh[k][h]
            row += [num(v[0]), num(v[1]), num(v[2]), num(v[3]), num(v[4]), f"{v[5]} / {v[6]} / {v[7]}", f"{v[8] / 25:+.2f}"]
        tot_ = [sum(hh[k][h][i] for k in ("2025", "2026")) for i in range(9)]
        row += [num(tot_[0]), num(tot_[2]), num(tot_[4]), f"{tot_[8] / 25:+.2f}"]
        hrows.append(row)
    sums = ["**sum**", ""]
    for k in ("2025", "2026", U):
        v = [sum(hh[k][h][i] for h in range(24)) for i in range(9)]
        sums += [f"**{num(v[0])}**", f"**{num(v[1])}**", f"**{num(v[2])}**", f"**{num(v[3])}**", f"**{num(v[4])}**", f"**{v[5]} / {v[6]} / {v[7]}**", f"**{v[8] / 25:+.2f}**"]
    tot_ = [sum(hh[k][h][i] for k in ("2025", "2026") for h in range(24)) for i in range(9)]
    sums += [f"**{num(tot_[0])}**", f"**{num(tot_[2])}**", f"**{num(tot_[4])}**", f"**{tot_[8] / 25:+.2f}**"]
    hrows.append(sums)
    o = ["# R13 (P-SIG): signals and trades per hour of day GMT+4, by year — counts, K0N base", "",
         "Hour = hour of day GMT+4 of the signal time (UTC hour beside it); the engine's night skip is hours 00-03 GMT+4 = 20:00-23:59 UTC (marked); hour 23 GMT+4 = 19:00 UTC, hour 22 = 18:00 UTC, hour 04 = 00:00 UTC (the first hour after the skip). "
         "Columns: raw = phase 1 without the activity gate; K0 = with it (before night); after night = K0 minus the night window; engine trades = rows of the K0N cell; traded = first-come; stop / small minus / win = counts of the traded rows; "
         "Σ % deposit = sum of the traded net (engine fills, position = deposit; seen, not pre-registered). No hour cut is chosen on these tables, and none on the 17th bucket.", ""]
    o.append(md("R13-a · per hour, by year", ["hour GMT+4", "UTC"] + [
        f"{lab}: {c}" for lab in ("2025", "2026", "17th") for c in ("raw", "K0", "after night", "engine trades", "traded", "stop / small / win", "Σ %")] + ["16 b.: raw", "16 b.: after night", "16 b.: traded", "16 b.: Σ %"], hrows))
    # hour x bucket matrices
    def matrix(title, f):
        mat = {h: Counter() for h in range(24)}
        for r in REC:
            if f(r):
                mat[r["hr"]][r["bk"]] += 1
        rows_ = []
        for h in range(24):
            tot16 = sum(mat[h][m] for m in MONTHS)
            rows_.append([f"{h:02d}" + (" night" if h < 4 else "")] + [mat[h][m] for m in MONTHS] + [tot16, mat[h][U]])
        rows_.append(["**sum**"] + [f"**{sum(mat[h][m] for h in range(24))}**" for m in MONTHS] + [f"**{sum(sum(mat[h][m] for m in MONTHS) for h in range(24))}**", f"**{sum(mat[h][U] for h in range(24))}**"])
        return md(title, ["hour GMT+4"] + [m[2:] for m in MONTHS] + ["16 b. sum", "17th seen, used up"], rows_)
    o.append(matrix("R13-b · raw signals (no gate, no filter): hour x month", lambda r: r["in_raw"]))
    o.append(matrix("R13-c · K0 stage (nc24 gate, before night): hour x month", lambda r: r["in_k0"]))
    o.append(matrix("R13-d · after night: hour x month", lambda r: r["in_k0"] and not r["night"]))
    o.append(matrix("R13-e · traded K0N (first-come): hour x month", lambda r: r["t0"] is not None and r["t0"]["fc"] == 1))
    # the activity gate by hour: share of raw removed per hour (counts)
    gate = Counter()
    for r in REC:
        if r["in_raw"] and not r["in_k0"]:
            gate[r["hr"]] += 1
    o.append(md("R13-f · rows removed by the nc24 gate, per hour (raw minus K0), all 16 buckets + 17th",
                ["hour GMT+4", "removed 16 b.", "removed 17th"], [[f"{h:02d}", sum(1 for r in REC if r["in_raw"] and not r["in_k0"] and r["hr"] == h and r["bk"] != U),
                                                                   sum(1 for r in REC if r["in_raw"] and not r["in_k0"] and r["hr"] == h and r["bk"] == U)] for h in range(24)]))
    open(f"{A_.out}/r13-hours.md", "w", encoding="utf-8").write("\n".join(o))

    # ================================================================ W-13 refused while busy
    refused = [r for r in fc0 if r["fc"] == 0]
    ref16 = [r for r in refused if r["bk"] != U]
    traded16 = [r for r in fc0 if r["fc"] and r["bk"] != U]
    dd = {}
    for r in refused:
        h = r["holder"]
        age = (r["ent"] - h["ent"]) / 60000.0
        left = (h["ext"] - r["ent"]) / 60000.0
        dd[id(r)] = (age, left)

    def abin(x):
        for lim, lab in ((1, "< 1 min"), (5, "1-5 min"), (15, "5-15 min"), (60, "15-60 min"), (240, "1-4 h"), (1440, "4-24 h")):
            if x < lim:
                return lab
        return ">= 24 h"
    BINS = ["< 1 min", "1-5 min", "5-15 min", "15-60 min", "1-4 h", "4-24 h", ">= 24 h"]
    pm = defaultdict(lambda: [0] * 7)   # per bucket: refused, same coin as the open trade, other coin, open = stop, small, win, same level
    for r in refused:
        h = r["holder"]
        v = pm[r["bk"]]
        v[0] += 1
        same = r["sym"] == h["sym"]
        v[1] += int(same)
        v[2] += int(not same)
        v[3] += int(h["cl"] == "stop")
        v[4] += int(h["cl"] == "small")
        v[5] += int(h["cl"] == "win")
        v[6] += int(same and r["level"] == h["level"])
    wr, s25, s26, tot, u = by_year_rows(pm, 7)
    o = ["# W-13 (P-SIG): the signals refused while a position is open — a count of what they were, K0N base", "",
         "«Refused while busy» = engine trades of the K0N cell that the one-deposit first-come rule does not take (their entry falls inside the open first-come trade). "
         "**The deposit gate refuses 11 of 626 engine trades to 13.11 (K0N; K5N 535 -> 528 = 7). The plan's 112 (= 727 - 615, +18 % setups) is a different object: 727 is TK-1040's count of engine candidates incl. its warm-up windows y06 / y07 (686 without them), which TK-1040 says are its trades (TK-1056 `protocol-draft.md:89` -> `kb/task/TK-1040/data/report40.md:31, 33`, `TK-1040.md:20`).** "
         "The R12 check lines list the stage counts of this dump. "
         "**Only counts of what the refused rows were are printed; their outcome (net, kind, win / stop) is not read and not printed** (no outcome as a lever until the owner's word on leverage, O15). "
         "The class of the OPEN trade is the traded trade's own (stop / small minus / win by its net).", ""]
    o.append(md("W-13-a · by bucket (signal day)", ["bucket", "refused", "same coin as the open trade", "other coin", "open trade is a stop", "open trade is a small minus", "open trade is a win", "same level (same coin)"], wr))
    hc = Counter()
    for r in refused:
        hc[(r["hr"], "u" if r["bk"] == U else "m")] += 1
    ht = Counter()
    for r in fc0:
        ht[(r["hr"], "u" if r["bk"] == U else "m")] += 1
    o.append(md("W-13-b · by hour GMT+4 (signal hour): refused, and the traded K0N of the same hour beside it", ["hour GMT+4", "refused 16 b.", "traded 16 b.", "refused 17th", "traded 17th"],
                [[f"{h:02d}", hc[(h, 'm')], ht[(h, 'm')], hc[(h, 'u')], ht[(h, 'u')]] for h in range(24)] +
                [["**sum**", f"**{sum(hc[(h, 'm')] for h in range(24))}**", f"**{sum(ht[(h, 'm')] for h in range(24))}**", f"**{sum(hc[(h, 'u')] for h in range(24))}**", f"**{sum(ht[(h, 'u')] for h in range(24))}**"]]))
    ab = Counter()
    for r in refused:
        ab[(abin(dd[id(r)][0]), "u" if r["bk"] == U else "m")] += 1
    lb = Counter()
    for r in refused:
        lb[(abin(dd[id(r)][1]), "u" if r["bk"] == U else "m")] += 1
    o.append(md("W-13-c · when in the open trade: minutes since the open trade's entry (age) and minutes until its exit (left), counts", ["bin", "age 16 b.", "age 17th", "left 16 b.", "left 17th"],
                [[b_, ab[(b_, 'm')], ab[(b_, 'u')], lb[(b_, 'm')], lb[(b_, 'u')]] for b_ in BINS] +
                [["**sum**", f"**{sum(ab[(b_, 'm')] for b_ in BINS)}**", f"**{sum(ab[(b_, 'u')] for b_ in BINS)}**", f"**{sum(lb[(b_, 'm')] for b_ in BINS)}**", f"**{sum(lb[(b_, 'u')] for b_ in BINS)}**"]]))
    cc = Counter(r["sym"] for r in ref16)
    o.append(md("W-13-d · coins with 2 or more refused rows (16 buckets), and the count of distinct coins", ["coin", "refused rows"], [[k, v] for k, v in cc.most_common() if v >= 2] +
                [["**distinct coins with a refused row**", f"**{len(cc)}**"], ["**rows**", f"**{len(ref16)}**"]]))
    kinds = Counter()
    for r in refused:
        kinds[(r["holder"]["kind"], "u" if r["bk"] == U else "m")] += 1
    o.append(md("W-13-e · the open trade's exit kind (the traded trade's own `kind`), counts", ["exit kind of the open trade", "refused 16 b.", "refused 17th"],
                [[k, kinds[(k, 'm')], kinds[(k, 'u')]] for k in sorted({k for k, _ in kinds})]))
    o.append(f"Check: refused 16 buckets {len(ref16)} (the plan's 112 = 727 - 615 is TK-1040's engine-candidate count, not this gate), first-come traded 16 buckets {len(traded16)}; refused 17th {len(refused) - len(ref16)}; "
             f"refused in the K0N cell that are K5N first-come trades: {sum(1 for r in ref16 if (r['w'], r['sym'], r['level'], r['rel']) in trade5 and trade5[(r['w'], r['sym'], r['level'], r['rel'])]['fc'])}.\n")
    open(f"{A_.out}/w13-busy.md", "w", encoding="utf-8").write("\n".join(o))
    with open(f"{A_.out}/w13-rows.csv", "w", encoding="utf-8", newline="") as f:
        cw = csv.writer(f)
        cw.writerow(["window", "bucket", "sym", "level", "signal_utc", "hour_gmt4", "open_sym", "open_level", "open_class", "open_kind", "open_age_min", "open_left_min"])
        for r in refused:
            h = r["holder"]
            cw.writerow([r["w"], r["bk"], r["sym"], r["level"], T.dt.datetime.fromtimestamp(r["a"] / 1000, T.UTC).strftime("%Y-%m-%d %H:%M:%S"), r["hr"], h["sym"], h["level"], h["cl"], h["kind"],
                         f"{dd[id(r)][0]:.1f}", f"{dd[id(r)][1]:.1f}"])

    # ================================================================ R10 level families
    # merged one-deposit first-come over base K0N engine trades + one family's engine trades (TK-983 rule, counts only; no money read)
    base_rows = [dict(r) for w in W for r in TR[(w, "x_e25_cn")][0]]
    fam = {}
    for c in ("lxD", "lxW", "lxP"):
        per_ = defaultdict(lambda: [0] * 6)
        fam_rows = []
        for w in W:
            for r in S[(w, c)]:
                v = per_[r["bk"]]
                v[0] += 1
                v[1] += int(r["hr"] >= 4)
            for r in TR[(w, c)][0]:
                per_[r["bk"]][2] += 1
                fam_rows.append(dict(r, src="fam"))
        both = [dict(r, src="base") for r in base_rows] + fam_rows
        both.sort(key=lambda r: (r["ent"], r["sym"], r["src"] != "base"))
        busy = -1
        for r in both:
            if r["ent"] >= busy:
                busy = r["ext"]
                per_[r["bk"]][3 if r["src"] == "fam" else 4] += 1
        fam[c] = per_
        for k in list(per_):
            per_[k][5] = per_[k][4] - pv[k][F12.index("traded")] if k in pv else 0      # base trades kept minus the stand-alone base first-come (negative = displaced)
    o = ["# R10 (P-SIG): level families in the dump — events per month of each level kind, counts", "",
         "Engine level sources present in the base build: pivot levels (the K0N base), `lx = 1` D (yesterday's high / low of the day UTC), `lx = 2` W (the last calendar UTC week), `lx = 3` P (centre of yesterday's highest-turnover volume-profile bin); "
         "round numbers and session extremes have no engine key: **not counted here** (the plan's route is the minute bars `/data/bars/m42`). Each family cell keeps the base signal filters (nc24 = 190 000, night skip with `fu = 1`) and the base exit keys; "
         "its engine trades are its OWN stand-alone portfolio (3 places). The merged columns pool the engine trades of the K0N base cell and of the family cell and apply the one-deposit first-come rule (entry >= the exit of the last kept; ties: base first) "
         "to the pool: «family kept» = family trades the deposit takes next to the base, «base kept» = base trades that survive (stand-alone base first-come: 615 in 16 buckets), the last column = the difference (negative = base trades displaced by a family trade that enters earlier). "
         "Counts only: no money is read, no per-trade value assumed, the family cells are not tuned. Plan reference: +1.0 pp needs +9 ... +14 trades a month at +0.07 ... +0.11 % a trade (модель).", ""]
    # pivot kinds in the base
    pk = defaultdict(lambda: [0] * 6)
    for r in REC:
        if not r["in_k0"]:
            continue
        v = pk[r["bk"]]
        i = 0 if r["nm"] <= 2 else 3
        v[i] += 1
        if not r["night"]:
            v[i + 1] += 1
        if r["t0"] is not None and r["t0"]["fc"] == 1:
            v[i + 2] += 1
    prow, *_ = by_year_rows(pk, 6)
    o.append(md("R10-a · pivot levels of the base by the number of pivot members at the signal (2 = pair, >= 3 = cascade): K0 stage / after night / traded K0N",
                ["bucket", "pair: K0", "pair: after night", "pair: traded", "cascade: K0", "cascade: after night", "cascade: traded"], prow))
    for c in ("lxD", "lxW", "lxP"):
        per_ = fam[c]
        vv = {k: list(v) for k, v in per_.items()}
        frow, *_ = by_year_rows(vv, 6)
        o.append(md(f"R10-{'bcd'['lxD lxW lxP'.split().index(c)]} · family {FAMILY[c]}: signals at the K0 stage / after night, own engine trades, merged with the base: family kept, base kept, base kept minus stand-alone base",
                    ["bucket", "signals K0 stage", "after night", "engine trades (own portfolio)", "merged: family kept", "merged: base kept", "merged: base kept minus stand-alone base (negative = displaced)"], frow))
    # traded base per bucket for the need line
    o.append(md("R10-e · the base's traded K0N per bucket, beside the need line", ["bucket", "traded K0N", "need for +1.0 pp (plan, модель)"],
                [[m if m != U else "17th (seen, used up)", per[m]["traded"], "+9 ... +14 a month"] for m in BUCKETS]))
    open(f"{A_.out}/r10-families.md", "w", encoding="utf-8").write("\n".join(o))

    # ================================================================ the dump itself (one row per raw-or-K0 pivot signal)
    with open(f"{A_.out}/psig.csv", "w", encoding="utf-8", newline="") as f:
        cw = csv.writer(f)
        cw.writerow(["window", "bucket", "sym", "level", "sig_utc", "hour_gmt4", "in_raw", "in_k0", "night", "h3", "nc24_count", "n60", "members", "level_age_min", "nxt_dist_bps", "engine_trade", "first_come", "k5n_trade", "k5n_first_come", "entry_refusal", "repeat", "left_at"])
        for r in sorted(REC, key=lambda x: (x["a"], x["sym"])):
            nd = ""
            lp_ = r["lp"]
            if r.get("nxt"):
                nd = f"{abs(r['nxt'] - (-lp_)) / abs(lp_) * 1e4:.1f}"
            f_ = lambda x: "" if x is None else x  # noqa: E731
            cw.writerow([r["w"], r["bk"], r["sym"], r["level"], T.dt.datetime.fromtimestamp(r["a"] / 1000, T.UTC).strftime("%Y-%m-%d %H:%M:%S"), r["hr"], int(r["in_raw"]), int(r["in_k0"]),
                         r["night"], f_(r["h3"]), f_(r["nc24n"]), f_(r["n60"]), r["nm"], r["rel"] // 60000 - r["born"], nd,
                         int(r["t0"] is not None), "" if r["t0"] is None else r["t0"]["fc"], int(r["t5"] is not None), "" if r["t5"] is None else r["t5"]["fc"],
                         r["er"] or "", int(r["repeat"]) if r["in_k0"] else "", left_at(r)])
    print("done", len(REC), "dump rows;", len(refused), "refused rows")


def left_at(r):
    """the stage at which a raw / K0 signal leaves the K0N chain (the order of R12-a: nc24, night, entry refusal, repeat, deposit, traded; entry refusal is counted before repeat)."""
    if not r["in_k0"]:
        return "nc24"
    if r["night"]:
        return "night"
    if r["t0"] is None:
        return "entry" if r["er"] is not None else ("repeat" if r["repeat"] else "other")
    return "traded" if r["t0"]["fc"] else "deposit"


def load_sigsx_all(w, c):
    """all dump rows of the (window, cell) as (ms, level, dist) triples (no ownership cut: the cache file holds the whole run)."""
    rows = []
    for r in csv.DictReader(open(f"{A_.run}/{w}/{c}/short-sigsx.csv", encoding="utf-8")):
        rows.append((int(r["sig_ms"]), int(r["level"]), int(r["dist_e8"])))
    return rows, 0


if __name__ == "__main__":
    main()
