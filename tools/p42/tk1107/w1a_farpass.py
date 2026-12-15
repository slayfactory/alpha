#!/usr/bin/env python3
"""TK-1107 Wave 1A: ONE read of the tick store for the far part, shared by W-05 / W-04 / W-06 / W-17 (reader, not one script per row; stored prints only, no engine).

For every setup of the base pool (626 rows on the 16 seen months, 615 first-come) and, with `--unseen`, the first-come K0N setups of the 27 days 14.11–10.12.2026 (seen, used up; the
isolation line of ev_tape is moved to 11.12.2026 00:00 so that 11–13.12 stay unread) the raw far-part path from the lot-0 fill is read once (pass55's model, `apre_rows53.one` first-of rule:
far stop S 6 %, +kR touch, pre-emption by the next first-come entry, 24 h cap; market exit = first print >= decision + 4 ms; exit cost 4.5 bps once, raw before fees):
  ft      first-touch time of a fall of 2.5 … 25 % from the fill (5 / 7.5 / 10 % = 2R / 3R / 4R: the caps W-05 asks for; pass55.json has only 10 / 15 / 20 / 25 %)
  V       the far-part end under H0 (stop / cap), A-pre without take (stop / pre / cap), A-pre with a take at k R (k 2 3 4 5 6 8 10) as [label, return %, time ms, MFE % before the end]
  btc     the BTC-bounce rule (`ceiling.bounce_fire` state machine, D bps drop then X bps off the low since the entry; fires only at or after the base exit) as an extra event on the
          p10k4 mechanism (`apb4_D_X`) and on the no-take mechanism (`ah0b_D_X`); the price-alone twin = the alt's own minute closes, Y bps off its own low (`apo4_Y`, `aho_Y`)
Output: one json list. srv, one process pool of --jobs workers, read only:
  PYTHONPATH=$PP /data/tk592/venv/bin/python w1a_farpass.py <out.json> [--unseen] [--jobs 4]
"""
import json
import multiprocessing as mp
import os
import sys

os.environ.setdefault("P42_TICKS25", "/data/tk1055/r/tk904w/ticks")      # the 2025 tick store moved here; the old default /data/tk904/w/ticks is gone from srv (read at import of ev_tape, so set it first)

import numpy as np

import apre_rows53 as AP
import common45 as K
import ev_tape as T
import w1a_common as C

CAP = AP.CAP
COST = AP.EXIT_COST
LAT = K.LAT
MIN = K.MIN
TH = (2.5, 5.0, 7.5, 10.0, 12.5, 15.0, 17.5, 20.0, 25.0)
KS = (2, 3, 4, 5, 6, 8, 10)
BTC_D = (0, 100, 200)
BTC_X = (10, 30, 50, 100, 200)
OWN_Y = (100, 300, 1000)
BTC = None
M0 = None


def btc_range(d0, d1):
    """BTCUSDT minute closes (e8) of the days d0 .. d1-1 (epoch days), carried forward over empty minutes; (m0, array)."""
    cs = []
    for d in range(d0, d1):
        st = K.STORES["2025"] if d * K.DAY < T.ms_of("2026-01-01") else K.STORES["2026"]
        x = st.day("BTCUSDT", d)
        cs.append(T.minute_closes(x[0], x[1], d) if x is not None else np.zeros(1440, np.int64))
    c = np.concatenate(cs)
    for i in range(1, len(c)):
        if c[i] == 0:
            c[i] = c[i - 1]
    return d0 * 1440, c


def fire_time(c, ref, ext, a_end, D, X):
    """decision ms of the first minute close (index >= 1) with close >= low x (1 + X bps) after a drop >= D bps from the running max at the low, at or after `ext` (the far part exists), before a_end."""
    if len(c) < 2 or c[0] <= 0:
        return None
    ar = np.arange(len(c))
    lo = np.minimum.accumulate(c)
    mx = np.maximum.accumulate(c)
    li = np.maximum.accumulate(np.where(c <= lo, ar, 0))
    hb = mx[li]
    cond = (c * 10_000 >= lo * (10_000 + X)) & ((hb - lo) * 10_000 >= hb * D) & (c > 0)
    close_ms = (ref + ar + 1) * MIN
    ok = cond & (ar >= 1) & (close_ms >= ext) & (close_ms < a_end)
    if not ok.any():
        return None
    return int((ref + int(np.argmax(ok)) + 1) * MIN)


def one(job):
    r, nxt = job
    a, e = r["ent"], r["ent_px"]
    tt, pp, _v, _b, _okd = K.STORES[r["per"]].span(r["sym"], a, a + CAP)
    out = dict(w=r["w"], sym=r["sym"], level=r["level"], sig=r["sig"], ent=a, ext=r["ext"], day=r["day"], fc=int(r["fc"]), u=int(r.get("u", 0)), kind=r["kind"], pnl=r["pnl"], px=int(e))
    if len(tt) == 0:
        out["none"] = True
        return out
    out["full"] = bool(a + CAP <= T.LAST_MS)
    ft = {}
    for th in TH:
        i = AP.first_le_i(pp, e * (1 - th / 100.0))
        ft[str(th)] = int(tt[i]) if i >= 0 else None
    out["ft"] = ft
    i_s = AP.first_ge_i(pp, e * 1.06)
    t_s = int(tt[i_s]) if i_s >= 0 else None
    t_n = nxt if (nxt is not None and nxt < a + CAP) else None
    out["t_s"], out["t_n"] = t_s, t_n

    def ret_at(t):
        j = min(int(np.searchsorted(tt, t + LAT, "left")), len(tt) - 1)
        return 100.0 * (1 - pp[j] / e)

    def mfe(t):
        j = len(tt) - 1 if t is None else max(min(int(np.searchsorted(tt, t, "right")) - 1, len(tt) - 1), 0)
        return max(0.0, 100.0 * (1 - float(np.min(pp[:j + 1])) / e))

    def close(rows_t):
        ev = [(t_s, "stop")] if t_s is not None else []
        ev += [(t, nm) for t, nm in rows_t if t is not None]
        if not ev:
            return ["cap", 100.0 * (1 - pp[-1] / e) - COST, None, mfe(None)]
        ev.sort(key=lambda x: x[0])
        t, nm = ev[0]
        if nm == "stop":
            return ["stop", 100.0 * (1 - pp[i_s] / e) - COST, t, mfe(t)]
        return [nm, ret_at(t) - COST, t, mfe(t)]
    out["rext"] = ret_at(r["ext"] - LAT)          # return % of the far notional if it were covered at the base exit (raw, no cost): the anchor of the absolute model
    t4_ = ft["10.0"]
    if t4_ is not None:                              # fall of the alt in the 10 minutes before the +4R touch (the price twin of a liquidation-run flag)
        jt = min(int(np.searchsorted(tt, t4_, "left")), len(tt) - 1)
        j0 = max(int(np.searchsorted(tt, t4_ - 10 * MIN, "left")) - 1, 0)
        out["fall10_k4"] = 100.0 * (1 - pp[jt] / pp[j0]) * -1.0       # positive = price fell in the 10 minutes before the touch
    V = {"h0": close([]), "aph0": close([(t_n, "pre")])}
    for k in KS:
        V[f"ap{k}"] = close([(ft[str(k * 2.5)], "take"), (t_n, "pre")])
    # BTC bounce and own-price twin as an extra event (decision at the minute close)
    ref = a // MIN - 1
    nmin = CAP // MIN + 3
    i0 = ref - M0
    c_btc = BTC[i0:i0 + nmin] if 0 <= i0 < len(BTC) - 1 else None
    a_end = a + CAP
    t4 = ft["10.0"]
    if c_btc is not None and len(c_btc) > 1 and (c_btc > 0).all():
        for D in BTC_D:
            for X in BTC_X:
                tf = fire_time(c_btc, ref, r["ext"], a_end, D, X)
                V[f"apb4_{D}_{X}"] = close([(t4, "take"), (t_n, "pre"), (tf, "btc")])
                V[f"ah0b_{D}_{X}"] = close([(t_n, "pre"), (tf, "btc")])
                V[f"fireb_{D}_{X}"] = [tf]
    cm = K.minute_closes_from_ticks(tt, pp, ref, nmin)
    if cm[0] == 0 and (cm > 0).any():
        cm[:int(np.argmax(cm > 0))] = cm[int(np.argmax(cm > 0))]       # the coin printed nothing in the minute before the entry: start from its first close
    if cm[0] > 0:
        for Y in OWN_Y:
            tf = fire_time(cm, ref, r["ext"], a_end, 0, Y)
            V[f"apo4_{Y}"] = close([(t4, "take"), (t_n, "pre"), (tf, "own")])
            V[f"aho_{Y}"] = close([(t_n, "pre"), (tf, "own")])
            V[f"fireo_{Y}"] = [tf]
    out["V"] = V
    return out


def init(m0, btc, lastms):
    global BTC, M0
    BTC, M0 = btc, m0
    T.LAST_MS = lastms


def main():
    args = sys.argv[1:]
    out = args[0]
    unseen = "--unseen" in args
    jobs = int(args[args.index("--jobs") + 1]) if "--jobs" in args else 4
    root = C.ROOT55
    base_all, _base = C.base_keys(root)
    bmap = {C.L.skey(r): r for r in base_all}
    ps = json.load(open("/data/tk1055/out/pass55.json"))
    pool = []
    for y in ps:
        b = bmap[(y["w"], y["sym"], y["level"], y["sig"])]
        pool.append(dict(w=y["w"], sym=y["sym"], level=y["level"], sig=y["sig"], ent=y["ent"], ext=b["ext"], day=y["day"], fc=y["fc"], per=y["per"], kind=b["kind"], pnl=b["pnl"], ent_px=b["ent_px"], u=0))
    nx = AP.next_entries(pool)
    jobs_l = list(zip(pool, nx))
    lastms = T.LAST_MS
    m0, btc = K.btc_minute_array("/data/tk1045/out/h418/btc_min.npz")
    if unseen:
        lastms = T.ms_of("2026-12-11")
        T.LAST_MS = lastms
        n_old = len(btc)
        d_new0 = int(m0 // 1440) + n_old // 1440
        _m, add = btc_range(d_new0, lastms // K.DAY)          # the stored npz stops at 13.11; the used-up days are appended from the store (BTCUSDT)
        if len(add) and add[0] == 0:
            add[0] = btc[-1]
        for i in range(1, len(add)):
            if add[i] == 0:
                add[i] = add[i - 1]
        btc = np.concatenate([btc, add])
        ur = C.unseen_rows()
        for r in ur:
            r["per"] = r["period"]
            r["ent_px"] = r["ent_px"]
            r["u"] = 1
        ents = sorted(r["ent"] for r in ur)
        for r in ur:
            j = int(np.searchsorted(np.array(ents), r["ent"], "right"))
            jobs_l.append((r, ents[j] if j < len(ents) else None))
        print(f"unseen first-come rows {len(ur)}", flush=True)
    print(f"setups {len(jobs_l)} (seen {len(pool)})", flush=True)
    with mp.Pool(jobs, initializer=init, initargs=(m0, btc, lastms)) as p:
        res = p.map(one, jobs_l, chunksize=4)
    bad = [x for x in res if x.get("none")]
    if bad:                                          # unreadable rows (no tick path): a silent «none» would read as a result; exit non-zero and keep the old output
        n25 = sum(1 for x in bad if x["day"] < "2026")
        print(f"ERROR: {len(bad)} of {len(res)} setups unreadable (2025 rows not read: {n25}); tick roots: P42_TICKS25={os.environ.get('P42_TICKS25')}; nothing written", flush=True)
        sys.exit(2)
    json.dump(res, open(out, "w"))
    print("written", out, len(res), "none: 0", flush=True)


if __name__ == "__main__":
    main()
