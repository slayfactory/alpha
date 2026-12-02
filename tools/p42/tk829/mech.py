"""TK-829: mechanism of a resting entry order on the tape (no P&L of variants). Runs on srv; reads base R2 (TK-822) CSVs + tick-store (read only).

Per R2 signal of the base run (traded + rejected by the entry rule; signals cut by the portfolio are not in the CSVs):
trigger trade T0 = signal trade (price P0), level L (setup role `level`), zone top Z (setup role `zone_entry`, if present).
Resting SELL stop: fill = first seller-side trade (bm) strictly after the trigger trade with t >= T0 + d, d in DELAYS ms (exchange-side delay, no credit).
Slip in bp of L: (fill - L)/L*1e4 (short: < 0 = already through the level); vs trigger: (fill - P0)/P0*1e4 (< 0 = worse for the seller).
Level reach: any trade px <= L within 60 s / 300 s after T0.  First-of-minute: the trigger is the first trade of its minute (the stop cannot rest before it).
Lot 2: trigger = first trade px <= L*(1+5 bp) strictly after lot-1 entry and before lot-1 exit; same fill model; R2 outcome from orders notes.
"""
import os, sqlite3, sys
import numpy as np, pandas as pd
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import tape, lib822 as L8

BASE = "/data/p42-tk822/base"
EXTRA = [("/data/p42-tk822/exec", v) for v in ("erejz", "erej", "elat", "epess")] + [("/data/p42-tk822/posthoc", v) for v in ("px", "pw", "pz0", "pz1", "plz")]
OUT = "/data/p42-tk829/tk829.sqlite"
DELAYS = [0, 1, 5, 20, 50, 200]
E2 = 5e-4

def levels(w):
    fr = []
    for root, v in [(BASE, "r2")] + EXTRA:
        f = f"{root}/{w}/{v}/short-setup.csv"
        if os.path.exists(f):
            s = pd.read_csv(f)
            fr.append(s[s.role.isin(["level", "zone_entry"])][["sym", "level", "sig_ms", "role", "px_e8"]])
    s = pd.concat(fr).drop_duplicates(["sym", "level", "sig_ms", "role"]).rename(columns={"level": "lvl"})
    s["role"] = s.role.map({"level": "L", "zone_entry": "Z"})
    s = s.pivot_table(index=["sym", "lvl", "sig_ms"], columns="role", values="px_e8", aggfunc="first")
    s.columns = list(s.columns)
    return s.reset_index()

_cache = {}
def day(sym, d):
    k = (sym, d)
    if k not in _cache:
        r = tape.read_day(sym, d)
        if r is None:
            r = tape.read_day_zip(sym, d)
        _cache[k] = r
    return _cache[k]

def ticks(sym, t0, t1):
    out = [day(sym, d) for d in range(t0 // tape.DAY_MS, t1 // tape.DAY_MS + 1)]
    out = [x for x in out if x is not None]
    if not out:
        return None
    return (np.concatenate([x[0] for x in out]), np.concatenate([x[1] for x in out]),
            np.concatenate([np.asarray(x[3], bool) for x in out]))

def fill_after(t, p, bm, i0, tt):
    j = max(int(np.searchsorted(t, tt, "left")), i0 + 1)
    m = np.flatnonzero(bm[j:])
    return (int(p[j + m[0]]), int(t[j + m[0]])) if len(m) else (None, None)

def reach(t, p, i0, T0, L, h):
    j = int(np.searchsorted(t, T0 + h, "right"))
    return bool(np.any(p[i0:j] <= L)) if j > i0 else False

rows, l2rows = [], []
for w, (t0, lo, hi, od) in L8.WIN.items():
    z = L8.t0_ms(w)
    tr = pd.read_csv(f"{BASE}/{w}/r2/short-trades.csv")
    rj = pd.read_csv(f"{BASE}/{w}/r2/short-entryrej.csv")
    o = pd.read_csv(f"{BASE}/{w}/r2/short-orders.csv", keep_default_na=False)
    lv = levels(w)
    e2 = o[(o.lot == 1) & (o.role == "e2") & (o.event != "place")].drop_duplicates(["sym", "level", "sig_ms"], keep="last")
    e2 = e2.set_index(["sym", "level", "sig_ms"])
    tr = tr.rename(columns={"level": "lvl"}).assign(cls="entered")
    rj = rj.rename(columns={"level": "lvl"}).assign(cls=rj.why, entry_ms=-1, exit_ms=-1)
    sigs = pd.concat([tr[["sym", "lvl", "sig_ms", "cls", "entry_ms", "exit_ms"]], rj[["sym", "lvl", "sig_ms", "cls", "entry_ms", "exit_ms"]]])
    sigs = sigs.merge(lv, on=["sym", "lvl", "sig_ms"], how="left")
    for r in sigs.itertuples(index=False):
        T0 = int(r.sig_ms) + z
        dd = L8.D.fromisoformat(tape.day_date(T0 // tape.DAY_MS))
        if not (L8.D.fromisoformat(lo) <= dd <= L8.D.fromisoformat(hi)):
            continue
        tend = max(T0 + 300_000, int(r.exit_ms) + z if r.exit_ms >= 0 else 0)
        tk = ticks(r.sym, T0 - 60_000, min(tend, T0 + 6 * 3_600_000))
        if tk is None:
            continue
        t, p, bm = tk
        i0 = int(np.searchsorted(t, T0, "left"))
        if i0 >= len(t) or t[i0] != T0:
            continue
        Lp = float(r.L) if pd.notna(r.L) else np.nan
        # signal trade = first trade at ms T0 inside the zone (several aggTrades share one ms)
        same = i0 + int(np.searchsorted(t[i0:], T0, "right"))
        inz = np.flatnonzero(p[i0:same] <= (r.Z if "Z" in sigs.columns and pd.notna(r.Z) else Lp * 1.003)) if Lp == Lp else []
        sig_ok = int(len(inz) > 0)
        if len(inz):
            i0 += int(inz[0])
        P0 = int(p[i0])
        rec = dict(win=w, sym=r.sym, lvl=int(r.lvl), sig=T0, sig_ok=sig_ok, n_same_ms=same - int(np.searchsorted(t, T0, 'left')), day=str(dd), per=L8.period_of(dd), cls=r.cls, P0=P0, L=Lp,
                   Z=float(r.Z) if "Z" in sigs.columns and pd.notna(r.Z) else np.nan,
                   first_min=int(t[i0 - 1] < (T0 // 60_000) * 60_000) if i0 > 0 else 1,
                   since_open=T0 - int(t[np.searchsorted(t, (T0 // 60_000) * 60_000, "left")]),
                   open_px=int(p[np.searchsorted(t, (T0 // 60_000) * 60_000, "left")]),
                   reach60=int(reach(t, p, i0, T0, Lp, 60_000)) if Lp == Lp else -1,
                   reach300=int(reach(t, p, i0, T0, Lp, 300_000)) if Lp == Lp else -1)
        for d in DELAYS:
            fp, ft = fill_after(t, p, bm, i0, T0 + d)
            rec[f"f{d}"] = fp if fp is not None else np.nan
            rec[f"ft{d}"] = (ft - T0) if ft is not None else np.nan
        rows.append(rec)
        if r.cls == "entered" and Lp == Lp:
            k = (r.sym, int(r.lvl), int(r.sig_ms))
            ev = e2.loc[k] if k in e2.index else None
            note = (ev["event"] + ":" + ev["note"]) if ev is not None else "none"
            e_ms, x_ms = int(r.entry_ms) + z, int(r.exit_ms) + z
            thr = Lp * (1 + E2)
            i1 = int(np.searchsorted(t, e_ms, "right")); i2 = int(np.searchsorted(t, x_ms, "left"))
            hit = np.flatnonzero(p[i1:i2] <= thr)
            l2 = dict(win=w, sym=r.sym, lvl=int(r.lvl), sig=T0, day=str(dd), per=rec["per"], r2=note, L=Lp,
                      immediate=int(float(fill_after(t, p, bm, i0, e_ms)[0] or np.inf) <= thr), trig=0)
            if len(hit):
                j = i1 + int(hit[0]); T2 = int(t[j])
                l2.update(trig=1, trig_px=int(p[j]), trig_ms=T2 - e_ms, gap_through=int(p[j] <= Lp))
                for d in DELAYS:
                    fp, ft = fill_after(t, p, bm, j, T2 + d)
                    l2[f"f{d}"] = fp if fp is not None and ft < x_ms else np.nan
                l2["reach300"] = int(reach(t, p, j, T2, Lp, 300_000))
            l2rows.append(l2)
    _cache.clear()
    print(w, len(rows), len(l2rows), flush=True)

os.makedirs(os.path.dirname(OUT), exist_ok=True)
S = pd.DataFrame(rows); S2 = pd.DataFrame(l2rows)
with sqlite3.connect(OUT) as c:
    S.to_sql("sig", c, if_exists="replace", index=False)
    S2.to_sql("lot2", c, if_exists="replace", index=False)
print("done", len(S), len(S2))
