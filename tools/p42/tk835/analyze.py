#!/usr/bin/env python3
"""TK-835 (PS-1133) step 3: clock check, per-event errors of the price models against the real best bid / ask, summary tables.

  analyze.py clock  WORKDIR   - clock check of PS-1133 as amended by PS-1134 (lowest ask of the states in [t - 1 ms, t]) (buyer prints of the tape within +-1 s of every event vs the ask of the last book update before the print); writes table `clock`
  analyze.py errors WORKDIR   - refuses to run when the clock share < 95 %; writes `snap`, `err`, `summary`, `spike` and WORKDIR/tables.md
WORKDIR holds events.csv (events.py) and book/*.tsv (pull.py: sym T rx_ms bid bsz ask asz, exchange time T, ms); tables go to WORKDIR/tk835.sqlite.
Definitions fixed before the first read of the errors:
  snapshot(t) = last book update with exchange time <= t (clock check: strictly < print time); bp = 1e4 * ratio;
  exit error = (model - ask) / ask, entry error = (bid - model) / bid (negative = optimistic, both);
  matched moment of an exit model: T0, Last, Tx0 -> trigger + 0; H4, D4 -> + 4; H200, Hb200, D200 -> + 200; entry: arrival (arr_ms), grid + 0 / 4 / 50 / 200;
  optimistic = model better than the real price by more than 1 tick (tick_e8 of the coin);
  CI = bootstrap over days (events of a day move together), 10 000 draws, seed 835; "closer" = least mean |error|;
  Sigma $ re-priced = sum over events of rem_usd * (model leg - real leg) / e * (1 + 3.15 bp) (exit; leg = px + 1 bp), size_usd * (bid - model) / model (entry, first order, entry leg only);
  spike = bid at trigger + 0 below the trigger threshold `thr_px`.
"""
import sqlite3
import sys

import numpy as np
import pandas as pd

sys.path.insert(0, "/data/p42-tk822/code")
import replica as R  # noqa: E402

MOMS = (0, 4, 50, 200)
EXIT_MODELS = {"T0": "m_t0", "Last": "m_last", "Tx0": "m_tx0", "H4": "m_h4", "H200": "m_h200", "Hb200": "m_hb200", "D4": "m_d4", "D200": "m_d200"}
MATCH = {"T0": 0, "Last": 0, "Tx0": 0, "H4": 4, "D4": 4, "H200": 200, "Hb200": 200, "D200": 200}
TAKER = 3.15e-4
GROUP = {"T0": "exchange", "Last": "exchange", "Tx0": "exchange", "H4": "bot", "H200": "bot", "Hb200": "bot", "D4": "bot", "D200": "bot"}


def e8(s):
    a, _, b = s.partition(".")
    return int(a) * 100_000_000 + int((b + "00000000")[:8])


def load_book(work):
    import glob

    fr = []
    for i, f in enumerate(sorted(glob.glob(f"{work}/book/*.tsv"))):
        if f.endswith("empty"):
            continue
        d = pd.read_csv(f, sep="\t", header=None, names=["sym", "T", "rx", "bid", "bsz", "ask", "asz"], dtype=str, keep_default_na=False)
        d["file"] = i
        fr.append(d)
    b = pd.concat(fr, ignore_index=True)
    b["T"] = b["T"].astype("int64")
    b["rx"] = b["rx"].astype("int64")
    b["bid8"] = [e8(x) for x in b.bid]
    b["ask8"] = [e8(x) for x in b.ask]
    b["bsz"] = b.bsz.astype(float)
    b["asz"] = b.asz.astype(float)
    b = b.drop_duplicates(["sym", "T", "rx", "bid8", "ask8", "bsz", "asz"])
    out = {}
    for sym, g in b.groupby("sym"):
        g = g.iloc[np.lexsort((g.file.to_numpy(), g.rx.to_numpy(), g["T"].to_numpy()))]
        out[sym] = {k: g[k].to_numpy() for k in ("T", "rx", "bid8", "ask8", "bsz", "asz")}
    return out


def snap(book, sym, t, strict=False):
    b = book.get(sym)
    if b is None:
        return None
    i = int(np.searchsorted(b["T"], t, "left" if strict else "right")) - 1
    if i < 0:
        return None
    return b["bid8"][i], b["ask8"][i], b["bsz"][i], b["asz"][i], int(t - b["T"][i])


def win(book, sym, t, up, incl_t=True):
    """States of the book during [t - 1 ms, t + up ms] (PS-1134): the state carried in from the last update before t - 1 plus every update inside.
    -> (ask_min, ask_max, bid_min, bid_max) or None. incl_t=False (clock-check variant): updates with T < t only (up = 0)."""
    b = book.get(sym)
    if b is None:
        return None
    T = b["T"]
    i0 = int(np.searchsorted(T, t - 1, "left"))
    i1 = int(np.searchsorted(T, t + up, "right" if incl_t else "left"))
    st = i0 - 1 if i0 > 0 else i0
    if st >= i1:
        return None
    a, d = b["ask8"][st:i1], b["bid8"][st:i1]
    return int(a.min()), int(a.max()), int(d.min()), int(d.max())


def clock(work):
    """PS-1134: buyer print price >= lowest ask of the book states in [t - 1 ms, t] - 1 tick; gate 95 %. The variant with updates T < t only (96.66 % in the first look) is printed beside."""
    ev = pd.read_csv(f"{work}/events.csv")
    book = load_book(work)
    tapes = R.Tapes()
    rows = []
    for k, r in ev.iterrows():
        t, px, q, bm = tapes.span(r.sym, int(r.trig_ms) - 1000, int(r.trig_ms) + 1000)
        n = ok = ok_x = nob = 0
        for j in np.flatnonzero(~bm):
            w = win(book, r.sym, int(t[j]), 0)
            wx = win(book, r.sym, int(t[j]), 0, incl_t=False)
            if w is None:
                nob += 1
                continue
            n += 1
            ok += int(px[j] >= w[0] - r.tick_e8)
            ok_x += int(wx is not None and px[j] >= wx[0] - r.tick_e8)
        rows.append({"id": k, "comp": r.comp, "ev": r.ev, "sym": r.sym, "day": r.day, "buyer_prints": n, "ok": ok, "ok_x": ok_x, "no_book": nob})
    c = pd.DataFrame(rows)
    con = sqlite3.connect(f"{work}/tk835.sqlite")
    c.to_sql("clock_ps1134", con, if_exists="replace", index=False)
    con.commit()
    tot, ok = c.buyer_prints.sum(), c.ok.sum()
    print(f"CLOCK PS-1134 buyer prints {tot} (no book {c.no_book.sum()}), price >= lowest ask in [t-1, t] - 1 tick: {ok} = {ok / tot:.4f}; updates T < t only: {c.ok_x.sum() / tot:.4f}")
    print("CLOCK PASS" if ok / tot >= 0.95 else "CLOCK FAIL - do not read the errors")


def diag(work):
    """Clock diagnosis after a failed check (PS-1133): share of buyer prints with price >= ask_before - 1 tick for book-time shifts, by coin and by day. No model errors are read."""
    ev = pd.read_csv(f"{work}/events.csv")
    book = load_book(work)
    tapes = R.Tapes()
    P = []
    for k, r in ev.iterrows():
        t, px, q, bm = tapes.span(r.sym, int(r.trig_ms) - 1000, int(r.trig_ms) + 1000)
        for j in np.flatnonzero(~bm):
            P.append((k, r.sym, r.day, int(t[j]), int(px[j]), int(r.tick_e8)))
    P = pd.DataFrame(P, columns=["id", "sym", "day", "t", "px", "tick"])
    P = P.drop_duplicates(["sym", "t", "px"]).reset_index(drop=True)  # events of two compositions share prints
    print("distinct buyer prints", len(P), "events", P.id.nunique())

    def share(shift, strict=True, sel=None):
        ok = np.zeros(len(P), bool)
        have = np.zeros(len(P), bool)
        for sym, g in P.groupby("sym"):
            b = book[sym]
            i = np.searchsorted(b["T"], g.t.to_numpy() + shift, "left" if strict else "right") - 1
            h = i >= 0
            ask = np.where(h, b["ask8"][np.maximum(i, 0)], 0)
            ok[g.index] = h & (g.px.to_numpy() >= ask - g.tick.to_numpy())
            have[g.index] = h
        return ok, have

    ok0, have0 = share(0)
    print(f"strict < t, shift 0: {ok0.sum()}/{have0.sum()} = {ok0.sum() / have0.sum():.4f}")
    rows = []
    for sh in list(range(-20, 21, 1)) + [-50, -100, -200, 50, 100, 200]:
        ok, have = share(sh)
        rows.append((sh, ok.sum() / have.sum()))
    d = pd.DataFrame(rows, columns=["shift_ms", "share"]).sort_values("shift_ms")
    print("shift of the book clock vs the tape (ask at T < t + shift):")
    print(d.to_string(index=False))
    P["ok"] = ok0
    print("by coin (share, n):")
    print(P.groupby("sym").ok.agg(["mean", "size"]).sort_values("mean").to_string())
    print("by day:")
    print(P.groupby("day").ok.agg(["mean", "size"]).to_string())
    bad = P[~P.ok].copy()
    bs = []
    for sym, g in bad.groupby("sym"):
        b = book[sym]
        i = np.searchsorted(b["T"], g.t.to_numpy(), "left") - 1
        bs.append(pd.DataFrame({"sym": sym, "t": g.t.to_numpy(), "dtick": (b["ask8"][i] - g.px.to_numpy()) / g.tick.to_numpy(), "age": g.t.to_numpy() - b["T"][i]}))
    bs = pd.concat(bs)
    print("violations: n", len(bs), "ask_before - price in ticks: quantiles", bs.dtick.quantile([.1, .5, .9, .99]).round(1).to_dict(), "age of the snapshot ms quantiles", bs.age.quantile([.1, .5, .9]).to_dict())
    print("violations with age < 5 ms:", int((bs.age < 5).sum()))
    # what the violations are: position inside a same-ms sweep and ask moves just before the print
    P["n_same_ms"] = P.groupby(["sym", "t"]).px.transform("size")
    P["first_in_ms"] = ~P.duplicated(["sym", "t"], keep="first")
    mins = np.zeros(len(P), np.int64)
    age = np.zeros(len(P), np.int64)
    for sym, g in P.groupby("sym"):
        b = book[sym]
        z = np.searchsorted(b["T"], g.t.to_numpy(), "left")
        a0 = np.maximum(np.searchsorted(b["T"], g.t.to_numpy() - 1, "left") - 1, 0)
        mins[g.index] = [int(b["ask8"][x:y].min()) for x, y in zip(a0, z)]
        age[g.index] = g.t.to_numpy() - b["T"][np.maximum(z - 1, 0)]
    P["ok_min1"] = P.px >= mins - P.tick
    P["age"] = age
    print("share ok: all", round(P.ok.mean(), 4), "| first print of its ms", round(P[P.first_in_ms].ok.mean(), 4), "n", int(P.first_in_ms.sum()), "| later prints of a ms", round(P[~P.first_in_ms].ok.mean(), 4), "n", int((~P.first_in_ms).sum()))
    print("alt A: ask = lowest ask over the last update before t-1 and all updates in [t-1, t):", round(P.ok_min1.mean(), 4))
    print("alt B: only prints whose last book update is >= 2 ms older (age >= 2):", round(P[P.age >= 2].ok.mean(), 4), "n", int((P.age >= 2).sum()), "of", len(P))
    print("violations: share with n_same_ms > 1:", round((P[~P.ok].n_same_ms > 1).mean(), 3), "| share that are first in ms:", round(P[~P.ok].first_in_ms.mean(), 3))
    print("same-ms count of violating vs ok prints (median):", P[~P.ok].n_same_ms.median(), P[P.ok].n_same_ms.median())


def boot(vals, days, B=10000, seed=835):
    vals = np.asarray(vals, float)
    ud, inv = np.unique(days, return_inverse=True)
    s = np.bincount(inv, weights=vals, minlength=len(ud))
    c = np.bincount(inv, minlength=len(ud)).astype(float)
    rng = np.random.default_rng(seed)
    idx = rng.integers(0, len(ud), size=(B, len(ud)))
    m = s[idx].sum(1) / np.maximum(c[idx].sum(1), 1)
    return float(np.percentile(m, 2.5)), float(np.percentile(m, 97.5))


def errors(work):
    con = sqlite3.connect(f"{work}/tk835.sqlite")
    c = pd.read_sql("select * from clock_ps1134", con)
    share = c.ok.sum() / c.buyer_prints.sum()
    assert share >= 0.95, f"clock check failed ({share:.4f}) - PS-1134: the measurement is not read"
    ev = pd.read_csv(f"{work}/events.csv")
    book = load_book(work)
    sn, er = [], []
    leg = lambda p: p + p // 10_000  # noqa: E731
    for k, r in ev.iterrows():
        moms = {str(w): int(r.trig_ms) + w for w in MOMS}
        if r.ev == "entry":
            moms["arr"] = int(r.arr_ms)
        for mname, t in moms.items():
            wb, wa = win(book, r.sym, t, 0), win(book, r.sym, t, 1)
            last = snap(book, r.sym, t)
            if wb is None or wa is None or last is None:
                continue
            # "до": lowest ask / highest bid in [t-1, t]; "после": highest ask / lowest bid in [t-1, t+1]
            ref = {"до": (wb[0], wb[3]), "после": (wa[1], wa[2])}
            sn.append({"id": k, "moment": mname, "ask_do": wb[0], "bid_do": wb[3], "ask_after": wa[1], "bid_after": wa[2], "bsz": last[2], "asz": last[3], "age_ms": last[4]})
            for way, (ask, bid) in ref.items():
                if r.ev == "exit":
                    if mname == "arr":
                        continue
                    for name, col in EXIT_MODELS.items():
                        m = int(r[col])
                        usd = -r.rem_usd * (leg(ask) - leg(m)) / r.e * (1 + TAKER)
                        er.append({"id": k, "comp": r.comp, "ev": "exit", "lot": r.lot, "kind": r.kind, "day": r.day, "model": name, "group": GROUP[name], "moment": mname,
                                   "matched": int(MATCH[name] == int(mname)), "way": way, "err_bp": 1e4 * (m - ask) / ask, "opt1": int(m < ask - r.tick_e8), "usd": usd})
                else:
                    m = int(r.m_p0)
                    er.append({"id": k, "comp": r.comp, "ev": "entry", "lot": r.lot, "kind": "entry", "day": r.day, "model": "P0", "group": "bot", "moment": mname,
                               "matched": int(mname == "arr"), "way": way, "err_bp": 1e4 * (bid - m) / bid, "opt1": int(m > bid + r.tick_e8), "usd": r.size_usd * (bid - m) / m})
    sn, er = pd.DataFrame(sn), pd.DataFrame(er)
    sn.to_sql("snap", con, if_exists="replace", index=False)
    er.to_sql("err", con, if_exists="replace", index=False)
    groups = []
    for comp in sorted(er.comp.unique()):
        e0 = er[er.comp == comp]
        groups.append((comp, "all", e0))
        for kd in sorted(e0.kind.unique()):
            groups.append((comp, kd, e0[e0.kind == kd]))
        for lt in sorted(e0.lot.unique()):
            groups.append((comp, f"lot{lt}", e0[e0.lot == lt]))
    summ = []
    for comp, sel, e0 in groups:
        for (evk, model, mom, way), g in e0.groupby(["ev", "model", "moment", "way"], sort=False):
            n = len(g)
            sg = g.err_bp.to_numpy()
            lo, hi = boot(sg, g.day.to_numpy())
            alo, ahi = boot(np.abs(sg), g.day.to_numpy())
            sd = sg.std(ddof=1) if n > 1 else float("nan")
            summ.append({"comp": comp, "sel": sel, "ev": evk, "model": model, "group": g.group.iloc[0], "moment": mom, "way": way, "matched": int(g.matched.iloc[0]), "n": n,
                         "days": g.day.nunique(), "mean_bp": sg.mean(), "ci_lo": lo, "ci_hi": hi, "abs_bp": np.abs(sg).mean(), "abs_lo": alo, "abs_hi": ahi, "opt1": g.opt1.mean(),
                         "usd": g.usd.sum(), "mde_bp": 2.8 * sd / np.sqrt(n) if n > 1 else float("nan")})
    sm = pd.DataFrame(summ)

    # PS-1134 reading: exchange-order models are read against "после" only, bot-order models under both ways
    def verdict(x):
        ways = ["после"] if x.group.iloc[0] == "exchange" else ["до", "после"]
        y = x[x.way.isin(ways)]
        if len(y) == len(ways) and (y.ci_hi < 0).all():
            return "optimistic"
        if len(y) == len(ways) and (y.ci_lo > 0).all():
            return "pessimistic"
        return "indistinct"

    vd = sm.groupby(["comp", "sel", "ev", "model", "moment"]).apply(verdict, include_groups=False).rename("verdict").reset_index()
    sm = sm.merge(vd, on=["comp", "sel", "ev", "model", "moment"], how="left")
    sm.to_sql("summary", con, if_exists="replace", index=False)
    # spike share and spread at the trigger (exits); PS-1134: spike = bid "после" at the trigger below the threshold
    sp = []
    for k, r in ev[ev.ev == "exit"].iterrows():
        row = {"id": k, "comp": r.comp, "kind": r.kind, "lot": r.lot, "day": r.day, "sym": r.sym, "thr": int(r.thr_px), "trig_px": int(r.trig_px), "tick": int(r.tick_e8), "trig_bm": bool(r.trig_bm)}
        for w in MOMS:
            t = int(r.trig_ms) + w
            wb, wa, last = win(book, r.sym, t, 0), win(book, r.sym, t, 1), snap(book, r.sym, t)
            row[f"bid_after{w}"] = wa[2] if wa else None
            row[f"bid_do{w}"] = wb[3] if wb else None
            row[f"ask_do{w}"], row[f"ask_after{w}"] = (wb[0] if wb else None), (wa[1] if wa else None)
            row[f"bsz{w}"], row[f"asz{w}"] = (last[2], last[3]) if last else (None, None)
        b = book.get(r.sym)
        m = (b["T"] >= r.trig_ms - 61_000) & (b["T"] <= r.trig_ms - 1_000)
        sps = 1e4 * (b["ask8"][m] - b["bid8"][m]) / b["bid8"][m]
        row["spread_pre_med"] = float(np.median(sps)) if m.any() else None
        sp.append(row)
    sp = pd.DataFrame(sp)
    sp["spread_do0"] = 1e4 * (sp.ask_do0 - sp.bid_do0) / sp.bid_do0
    sp["spread_after0"] = 1e4 * (sp.ask_after0 - sp.bid_after0) / sp.bid_after0
    sp["spike"] = sp.bid_after0 < sp.thr
    sp["spike_do"] = sp.bid_do0 < sp.thr
    sp["depth_ask_usd"] = sp.asz0 * sp.ask_do0 / 1e8
    sp.to_sql("spike", con, if_exists="replace", index=False)
    con.commit()
    write_md(work, sm, sp, c)


def fmt(x, d=1):
    return "–" if x is None or (isinstance(x, float) and np.isnan(x)) else f"{x:+.{d}f}"


def closest(x):
    """Least mean |error| per way (PS-1134 point 3: 'closer' only when the same model wins under both ways)."""
    return {way: g.sort_values("abs_bp").model.iloc[0] for way, g in x.groupby("way")}


def write_md(work, sm, sp, c):
    L = [f"Часы (PS-1134): {c.ok.sum()} из {c.buyer_prints.sum()} сделок покупателя ({c.ok.sum() / c.buyer_prints.sum():.2%}); без стакана {c.no_book.sum()}.\n"]
    for comp in sorted(sm.comp.unique()):
        for evk in ("exit", "entry"):
            x = sm[(sm.comp == comp) & (sm.sel == "all") & (sm.ev == evk)]
            if x.empty:
                continue
            L.append(f"\n**{comp}, {evk}** (n = {x.n.max()}, суток {x.days.max()})\n")
            L.append("| модель | момент | аск | n | ошибка со знаком, бп [ДИ] | по модулю, бп | оптим. > 1 шага | Σ $ перецена | MDE, бп | вывод |")
            L.append("|---|---|---|---|---|---|---|---|---|---|")
            xm = x[x.matched == 1]
            for r in xm.sort_values(["group", "model", "way"]).itertuples():
                if r.group == "exchange" and r.way == "до":
                    continue
                L.append(f"| {r.model} | +{r.moment} | {r.way} | {r.n} | {fmt(r.mean_bp)} [{fmt(r.ci_lo)}; {fmt(r.ci_hi)}] | {r.abs_bp:.1f} | {r.opt1:.0%} | {r.usd:+.2f} | {fmt(r.mde_bp)} | {r.verdict} |")
            for grp in ("exchange", "bot"):
                z = xm[xm.group == grp]
                if z.empty:
                    continue
                L.append(f"\nближе ({grp}, по модулю, по способам): {closest(z if grp == 'bot' else z[z.way == 'после'])}")
            L.append("\nсетка (ошибка со знаком, бп; до / после):\n")
            L.append("| модель | +0 | +4 | +50 | +200 |")
            L.append("|---|---|---|---|---|")
            for model, g in x.groupby("model"):
                cells = []
                for mm in ("0", "4", "50", "200", "arr"):
                    d = g[g.moment == mm].set_index("way").mean_bp
                    if len(d):
                        cells.append(f"{mm}: {fmt(d.get('до'))} / {fmt(d.get('после'))}")
                L.append(f"| {model} | " + " | ".join(cells) + " |")
    L.append("\n**По видам и пакетам (согласованные моменты; аск «после» для заявки на бирже, «до» / «после» для заявки бота)**\n")
    L.append("| состав | срез | модель | аск | n | со знаком, бп [ДИ] | по модулю | оптим. | Σ $ |")
    L.append("|---|---|---|---|---|---|---|---|---|")
    z = sm[(sm.sel != "all") & (sm.matched == 1) & ~((sm.group == "exchange") & (sm.way == "до"))]
    for r in z.sort_values(["comp", "sel", "ev", "model", "way"]).itertuples():
        L.append(f"| {r.comp} | {r.sel} | {r.model} | {r.way} | {r.n} | {fmt(r.mean_bp)} [{fmt(r.ci_lo)}; {fmt(r.ci_hi)}] | {r.abs_bp:.1f} | {r.opt1:.0%} | {r.usd:+.2f} |")
    L.append("\n**Всплеск (бид «после» ниже порога срабатывания)**\n")
    L.append("| состав | вид | n | бид после < порога +0 | бид до < порога +0 | +4 | +50 | +200 | спред +0 до, бп (медиана) | спред +0 после | спред за 60 с до | глубина аска, $ (медиана) |")
    L.append("|---|---|---|---|---|---|---|---|---|---|---|---|")
    for comp in sorted(sp.comp.unique()):
        for kd, g in [("все", sp[sp.comp == comp])] + [(k, g) for k, g in sp[sp.comp == comp].groupby("kind")]:
            sh = [f"{(g[f'bid_after{w}'] < g.thr).sum()}/{g[f'bid_after{w}'].notna().sum()}" for w in MOMS]
            L.append(f"| {comp} | {kd} | {len(g)} | {sh[0]} | {(g.bid_do0 < g.thr).sum()}/{g.bid_do0.notna().sum()} | {sh[1]} | {sh[2]} | {sh[3]} | {g.spread_do0.median():.1f} | {g.spread_after0.median():.1f} | {g.spread_pre_med.median():.1f} | {g.depth_ask_usd.median():.0f} |")
    open(f"{work}/tables.md", "w", encoding="utf-8").write("\n".join(L))
    print("\n".join(L))


if __name__ == "__main__":
    {"clock": clock, "errors": errors, "diag": diag}[sys.argv[1]](sys.argv[2])
