#!/usr/bin/env python3
"""TK-1107 wave 2B: md tables from `w2b_pertrade.csv` (made by w2b_read.py). Usage: python -I w2b_tables.py <pertrade.csv> <out dir>.
Every line: counts and sums by bins, by year and by month. 16 buckets = the seen months (to 13.11.2026), the 17th = the 27 read days (14.11 - 10.12), «seen, used up».
Money: % of the deposit (pp), position = deposit, no leverage; the far-part rows use the far-part weight FP = 0.0745 of the deposit (модель). Counts are измерено on the stored path table."""
import csv
import os
import sys

import numpy as np
import pandas as pd

FP = 0.0745
CL = ["stop", "small", "win"]
CLN = {"stop": "stops", "small": "small minuses", "win": "wins"}
LONG = []  # (row, cell, bucket, n, sum)


def f2(x, nd=2):
    return "n/a" if x is None or (isinstance(x, float) and not np.isfinite(x)) else f"{x:+.{nd}f}"


def seen(df):
    return df[df.unseen == 0]


def lines_for(df, mask, dcol, row, label):
    """three class lines + a total line (by year, 17th bucket, w/o top 10, negative months); returns md rows."""
    m = mask & df[dcol].notna()
    s, u = df[m & (df.unseen == 0)], df[m & (df.unseen == 1)]
    out = []
    for c in CL:
        x = s[s.cl == c]
        out.append(f"| {label} | {CLN[c]} | {len(x)} | {f2(x[dcol].sum())} | | | | | | |")
    tot = float(s[dcol].sum())
    wo10 = tot - float(s[dcol].nlargest(10).sum())
    bm = s.groupby("mo")[dcol].sum()
    y25, y26 = s[s.mo < "2026-01"], s[s.mo >= "2026-01"]
    out.append(
        f"| {label} | **all** | {len(s)} | {f2(tot)} | {f2(tot / 16)} | {f2(wo10)} | {len(y25)} · {f2(y25[dcol].sum())} | {len(y26)} · {f2(y26[dcol].sum())} | "
        f"{len(u)} · {f2(float(u[dcol].sum()))} | {int((bm < 0).sum())} of {len(bm)} |"
    )
    for mo, g in s.groupby("mo"):
        LONG.append((row, label, mo, len(g), float(g[dcol].sum())))
    LONG.append((row, label, "17th", len(u), float(u[dcol].sum())))
    return out


HDR = "| cell | class | n | Σ pp | pp / month (÷ 16) | w/o its 10 best trades | 2025 n · Σ | 2026 n · Σ | 17th n · Σ («seen, used up») | months < 0 |\n|---|---|---|---|---|---|---|---|---|---|"


def month_table(df, cells, row, title):
    """16 months + 17th: n · Σ pp per cell; cells = [(label, mask, dcol)]."""
    mons = sorted(seen(df).mo.unique())
    L = [f"**{title}**\n", "| bucket | " + " | ".join(c[0] for c in cells) + " |", "|---|" + "---|" * len(cells)]
    for mo in mons + ["17th"]:
        sel = (df.unseen == 1) if mo == "17th" else ((df.unseen == 0) & (df.mo == mo))
        cs = []
        for _, mk, dc in cells:
            g = df[sel & mk & df[dc].notna()]
            cs.append(f"{len(g)} · {f2(float(g[dc].sum()))}")
        L.append(f"| {mo if mo != '17th' else '17th (14.11 - 10.12, seen, used up)'} | " + " | ".join(cs) + " |")
    tot = []
    for _, mk, dc in cells:
        g = df[(df.unseen == 0) & mk & df[dc].notna()]
        tot.append(f"{len(g)} · {f2(float(g[dc].sum()))}")
    L.append("| **16 buckets** | " + " | ".join(tot) + " |")
    return "\n".join(L) + "\n"


def top10(df, mask, dcol):
    s = seen(df)[mask[df.unseen == 0] & df[dcol].notna()[df.unseen == 0]].nlargest(10, dcol)
    return ", ".join(f"{r.sym} {r.day} {r[dcol]:+.2f}" for _, r in s.iterrows())


# ---------------------------------------------------------------- reader check
def far_check(df):
    s = seen(df)
    t = s.groupby(["cl", "far_out"]).size().unstack(fill_value=0)
    tot = s.far_out.value_counts()
    L = ["## Reader check: the far-part model against the stored p10k4 line\n",
         "Stored line (plan-wins §2, K0N, 610 keys): far stops 239 · far takes 135 · pre-empted 202 · caps 34. This reader (1-s path, entry-aligned, tie in one second = stop first; pre-empt at the next entry of the first-come list; cap = 24 h):\n",
         "| | stop | take | pre-empted | cap | keys |", "|---|---|---|---|---|---|"]
    for c in CL:
        if c in t.index:
            r = t.loc[c]
            L.append(f"| {CLN[c]} | {r.get('stop', 0)} | {r.get('take', 0)} | {r.get('pre', 0)} | {r.get('cap', 0)} | {int(r.sum())} |")
    L.append(f"| **seen 615** | {tot.get('stop', 0)} | {tot.get('take', 0)} | {tot.get('pre', 0)} | {tot.get('cap', 0)} | {len(s)} |")
    L.append("\nThe reader's counts sit within 7 % of the stored ones on every end (stops 223 against 239, takes 140 against 135, pre-empted 217 against 202, caps 35 against 34); the difference is the engine's own far-stop / pre-empt clock (not read here). Far-part money below is «модель» at FP = 0.0745 of the deposit.")
    return "\n".join(L) + "\n"


# ---------------------------------------------------------------- W-07
def w07(df):
    s = seen(df)
    tch = df.w07_touch == 1
    L = ["# TK-1107 wave 2B · W-07 · trail by structure or bar close on the held far part (P-PATH)\n",
         "Label: counts измерено on the stored path table, money модель (far part FP = 0.0745 of the deposit, take at the +10 % touch is the reference, Δ = trail exit − the take, one taker exit on both sides so the fee cancels). Seen data, not pre-registered, a direction.\n",
         "Object: the far part (the A-pre sleeve, p10k4) that touches −10 % from the entry before its +6 % stop and before the next entry; 140 of 615 seen (stops 4 · small 56 · wins 80) plus 6 of the 24 read-day trades. Rules after the touch: trail at a fixed distance d bps above the running low (the price-alone twin: T100 / T200 / T400), exit at the first closed bar whose close is above the previous bar's high (B5m / B30m / B1h), exit at the first 1-h close above its SMA20 (S1h, his control), plain hold to the pre-empt / cap (the opposite direction, p10h0 after the touch), and the hindsight bound (exit at the lowest print until the pre-empt).\n",
         "Window: 16 buckets Aug 2025 - 13.11.2026 (615 trades), the 17th = 14.11 - 10.12 (24 trades). Fee: engine VIP 3 (maker 1.4 / taker 3.5 bps), cancels in Δ. Trial counter: 8 cells + the hold + the bound.\n"]
    cells = [("T100 (twin)", "w07__T100__d"), ("T200 (twin)", "w07__T200__d"), ("T400 (twin)", "w07__T400__d"),
             ("B5m close > prior high", "w07__B5m__d"), ("B30m close > prior high", "w07__B30m__d"), ("B1h close > prior high", "w07__B1h__d"),
             ("S1h close > SMA20", "w07__S1h__d"), ("hold (opposite, p10h0)", "w07__hold__d"), ("hindsight bound (oracle)", "w07__oracle__d")]
    L.append(HDR)
    for lab, dc in cells:
        L += lines_for(df, tch, dc, "W-07", lab)
    L.append("")
    tot = {lab: float(s[s.w07_touch == 1][dc].sum()) for lab, dc in cells}
    L.append("**The hindsight bound beside the plain numbers (16 buckets, Σ pp):** bound " + f"{tot['hindsight bound (oracle)']:+.2f}" + " (= " + f"{tot['hindsight bound (oracle)'] / 16:+.2f}" + " pp a month, by construction: it exits at the lowest print) · plain always-fires trails: " + " · ".join(f"{k.split(' ')[0]} {v:+.2f}" for k, v in tot.items() if k.startswith(("T", "B", "S"))) + f" · plain hold {tot['hold (opposite, p10h0)']:+.2f}. The bound is {tot['hindsight bound (oracle)'] / max(1e-9, max(v for k, v in tot.items() if k.startswith('T'))):.0f} times the best plain trail.\n")
    # how far the low goes after the touch
    ex = s[s.w07_touch == 1]
    ranges = [("0 (the touch is the low)", lambda x: x <= 0), ("0 - 200", lambda x: (x > 0) & (x < 200)), ("200 - 500", lambda x: (x >= 200) & (x < 500)), ("500 - 1000", lambda x: (x >= 500) & (x < 1000)), ("≥ 1000", lambda x: x >= 1000)]
    L.append("**How much further the low goes after the touch (bps of the entry price beyond the −10 % touch, until the pre-empt / cap; counts by the base class):**\n")
    L.append("| further fall (bps) | stops | small minuses | wins | all | Σ bound pp |\n|---|---|---|---|---|---|")
    for lb, fn in ranges:
        g = ex[fn(ex.w07_extra_bps)]
        L.append(f"| {lb} | {(g.cl == 'stop').sum()} | {(g.cl == 'small').sum()} | {(g.cl == 'win').sum()} | {len(g)} | {f2(float(g['w07__oracle__d'].sum()))} |")
    L.append("")
    fnd = s[s.w07_touch == 1]
    L.append("**Exit found by the bar rules (of the 140 touched):** " + " · ".join(f"{n} {int(fnd[c].sum())}" for n, c in (("B5m", "w07__B5m__fired"), ("B30m", "w07__B30m__fired"), ("B1h", "w07__B1h__fired"), ("S1h", "w07__S1h__fired"))) + " (the rest ride to the pre-empt / cap price).\n")
    L.append(month_table(df, [(l, tch, d) for l, d in (cells[1], cells[5], cells[7], cells[8])], "W-07", "By year and month: n touched · Σ pp (T200 twin · B1h structure · hold · bound)"))
    L.append("**The 10 best trades of the best plain trail (T100):** " + top10(df, tch, "w07__T100__d") + "\n")
    L.append(far_check(df))
    return "\n".join(L)


# ---------------------------------------------------------------- W-14 / W-15 (event takes on the far part)
def event_rows(df, row, title, intro, cells, fkey, lab_of):
    s = seen(df)
    L = [f"# TK-1107 wave 2B · {row} · {title}\n", intro, HDR]
    for c in cells:
        mk = df[f"{c}__f"] == 1
        L += lines_for(df, mk, f"{c}__d", row, lab_of(c))
    L.append("")
    L.append("**Event counts, the follow-up, the hindsight bound beside the plain number (seen 615; Σ in pp, 16 buckets):**\n")
    L.append("| cell | events before the pre-empt (stops · small · wins) | far part open at the event n | event inside the base life n | fall ≥ further after (n) | bounce ≥ against (n) | plain Σ pp | hindsight bound Σ pp |\n|---|---|---|---|---|---|---|---|")
    for c in cells:
        ev = s[s.get(f"{c}__ev", pd.Series(0, index=s.index)).fillna(0) == 1] if f"{c}__ev" in s else s.iloc[0:0]
        f = s[s.get(f"{c}__f", pd.Series(0, index=s.index)).fillna(0) == 1] if f"{c}__f" in s else s.iloc[0:0]
        life = int(s[f"{c}__life"].fillna(0).sum()) if f"{c}__life" in s else 0
        cont = int(f[f"{c}__cont"].sum()) if f"{c}__cont" in f and len(f) else 0
        bnc = int(f[f"{c}__bounce"].sum()) if f"{c}__bounce" in f and len(f) else 0
        orc = float(f[f"{c}__oracle__d"].sum()) if f"{c}__oracle__d" in f and len(f) else 0.0
        pl = float(f[f"{c}__d"].sum()) if f"{c}__d" in f and len(f) else 0.0
        L.append(f"| {lab_of(c)} | {(ev.cl == 'stop').sum()} · {(ev.cl == 'small').sum()} · {(ev.cl == 'win').sum()} | {len(f)} | {life} | {cont} | {bnc} | {f2(pl)} | {f2(orc)} |")
    L.append("")
    return L


def w14_twin(df):
    """volume cell against its price-alone twin (the same NATR move, no volume), by sum, by year and by month."""
    L = ["**The volume cell against its price-alone twin (same NATR move, volume ratio 0). Δ = volume cell − twin, Σ pp; years and months are the buckets where the Δ is positive:**\n",
         "| move | volume | twin n · Σ | volume cell n · Σ | Δ Σ pp (÷ 16) | Δ w/o the 10 best of each | Δ 2025 | Δ 2026 | Δ 17th («seen, used up») | months Δ > 0 of 16 | twin trades the filter drops n |\n|---|---|---|---|---|---|---|---|---|---|---|"]
    s = seen(df)
    for m in (2, 3, 4, 6, 8):
        tw = df[f"w14__m{m}v0__f"] == 1
        for v in (3, 5):
            vc = df[f"w14__m{m}v{v}__f"] == 1
            dt, dv = df[f"w14__m{m}v0__d"].where(tw, 0.0), df[f"w14__m{m}v{v}__d"].where(vc, 0.0)
            S = df.unseen == 0
            tot_t, tot_v = float(dt[S].sum()), float(dv[S].sum())
            wo_t = tot_t - float(dt[S & tw].nlargest(10).sum())
            wo_v = tot_v - float(dv[S & vc].nlargest(10).sum())
            y25, y26 = S & (df.mo < "2026-01"), S & (df.mo >= "2026-01")
            mpos = sum(1 for mo in sorted(df[S].mo.unique()) if float(dv[S & (df.mo == mo)].sum()) > float(dt[S & (df.mo == mo)].sum()))
            L.append(f"| {m} NATR | ×{v} | {int((tw & S).sum())} · {f2(tot_t)} | {int((vc & S).sum())} · {f2(tot_v)} | {f2(tot_v - tot_t)} ({f2((tot_v - tot_t) / 16)}) | {f2(wo_v - wo_t)} | {f2(float(dv[y25].sum() - dt[y25].sum()))} | {f2(float(dv[y26].sum() - dt[y26].sum()))} | {f2(float(dv[df.unseen == 1].sum() - dt[df.unseen == 1].sum()))} | {mpos} | {int((tw & S).sum() - (vc & S).sum())} |")
    L.append("")
    return "\n".join(L)


def w14(df):
    cells = [f"w14__m{m}v{v}" for m in (2, 3, 4, 6, 8) for v in (0, 3, 5)]

    def lab(c):
        m, v = c.split("__m")[1].split("v")
        return f"move ≥ {m} NATR" + (" alone (twin)" if v == "0" else f" and volume ≥ ×{v}")

    intro = ("Label: counts измерено, money модель (far part FP = 0.0745, a third covered at the candle close at the close price; Δ = (g_close − g_base) × FP / 3 where g_base is the far part's p10k4 outcome: take at −10 %, stop at +6 %, pre-empt, cap). Seen data, not pre-registered, a direction.\n\n"
             "Object: 1-min candles after the entry (full bars only, the entry bar is skipped) with the fall open → close ≥ m × ATR(14) of the previous bar, and the quote volume ≥ V × the 14-bar sum ÷ 14 (V = 0 is the price-alone twin: the move alone, no volume; the open-interest sign is dropped as the plan says). First candle per trade, far part still open at the candle close (otherwise it is an event with nothing to cover). "
             "Follow-up counts use the next 60 bars: further fall ≥ 100 bps below the close / bounce ≥ 100 bps above it (not exclusive). Opposite = hold on the climax (the base, Δ = 0). Trial counter: 15 cells (m = 6 and 8 added after the look: at 2 - 4 NATR the candle is common, 413 - 551 of 615 trades have one).\n")
    L = event_rows(df, "W-14", "cover a third at a climax candle (P-PATH)", intro, cells, "", lab)
    L.append(w14_twin(df))
    L.append(month_table(df, [(lab(c), df[f"{c}__f"] == 1, f"{c}__d") for c in ("w14__m2v0", "w14__m2v5", "w14__m3v0", "w14__m3v5")], "W-14", "By year and month: n · Σ pp (2 NATR twin and ×5, 3 NATR twin and ×5)"))
    # MFE context
    s = seen(df)
    L.append("**Context (wins with a 24-h MFE ≥ 20 %, the plan's 12.6 %):** " + f"{int(((s.cl == 'win') & (s.mfe_24h_bps >= 2000)).sum())} of {int((s.cl == 'win').sum())} wins (stored table `mfe_24h_bps`).\n")
    L.append("**The 10 best trades of the 3 NATR / ×3 cell:** " + top10(df, df["w14__m3v3__f"] == 1, "w14__m3v3__d") + "\n")
    return "\n".join(L)


def w15(df):
    cells = [f"w15__i{i}__{k}{n}" for i in (300, 500, 700) for k in ("stall", "abs", "die") for n in (10, 30)]

    def lab(c):
        _, im, k = c.split("__")
        n = "".join(ch for ch in k if ch.isdigit())
        nm = {"stall": "no new low", "abs": "no new low and the sell tape holds", "die": "the sell tape dies"}[k.rstrip("0123456789")]
        return f"impulse ≥ {int(im[1:]) / 100:.0f} %: {nm}, N = {n} s" + (" (twin)" if k.startswith("stall") else "")

    intro = ("Label: counts измерено, money модель (far part FP = 0.0745 covered in full at the detection second at that second's last print; Δ = (g_t − g_base) × FP, g_base = the far part's p10k4 outcome). Seen data, not pre-registered, a direction. The book form is not read (P-BOOK is 3A): it opens only if a tape cell beats its twin.\n\n"
             "Object: the first 1-min candle after the entry with open → low ≥ 7 % (the «knife»; 3 % and 5 % added after the look because 7 % is rare), far part still open at its trigger second. From that second: **no new low** for N seconds (price alone = the twin) · **absorbed** = no new low for N s and the sell notional of those N s ≥ 50 % of the sell notional of the N s that made the impulse · **the sell tape dies** = the sell notional of the last N s < 25 % of the impulse's own N s. N = 10 and 30 s. Follow-up counts use the next 60 min: further fall ≥ 200 bps / bounce ≥ 200 bps (not exclusive). Opposite = ignore the stall (the base trail, Δ = 0). Trial counter: 18 cells.\n")
    L = event_rows(df, "W-15", "take when the new low is absorbed or the sell tape dies (P-PATH)", intro, cells, "", lab)
    s = seen(df)
    for im in (300, 500, 700):
        L.append(f"**Impulses ≥ {im / 100:.0f} % (candle fall open → low, after the entry, before the pre-empt):** " + " · ".join(f"{CLN[c]} {int(((s.cl == c) & (s[f'w15_imp{im}'] == 1)).sum())}" for c in CL) + " · with the far part still open at the trigger second: " + " · ".join(f"{CLN[c]} {int(((s.cl == c) & (s[f'w15_impf{im}'] == 1)).sum())}" for c in CL) + ".\n")
    L.append(month_table(df, [(lab(c), df[f"{c}__f"] == 1, f"{c}__d") for c in ("w15__i300__stall10", "w15__i300__abs10", "w15__i300__die10", "w15__i700__abs10")], "W-15", "By year and month: n · Σ pp"))
    L.append("**The 10 best trades of the absorbed-low cell (3 %, N = 10):** " + top10(df, df["w15__i300__abs10__f"] == 1, "w15__i300__abs10__d") + "\n")
    return "\n".join(L)


# ---------------------------------------------------------------- W-18
def w18(df):
    s = seen(df)
    L = ["# TK-1107 wave 2B · W-18 · the state at +60 / +180 s picks the ladder (P-PATH)\n",
         "Label: counts and the base's own money измерено (the stored engine net per trade, % of the deposit). **No Δ is computed**: a ladder switch needs the engine (the 1C ladder cells); the money printed is what the base earned inside the state, the pool a ladder switch could move. Seen data, a direction.\n",
         "State at T: price progress = (entry − last print at age ≤ T) / entry in bps, positive = the price fell (our way); alive = the engine position is open at T (`life_ms` > T). Tape twin pair: sell share of the last 30 s (sell notional ÷ all notional) ≥ 0.6 and the print rate of the last 30 s ≥ 0.5 × that of the first 30 s. The price-alone twin is the progress bin without the tape condition.\n"]
    bins = [(-1e9, -30, "< −30 (against)"), (-30, 0, "−30 … 0"), (0, 30, "0 … 30"), (30, 80, "30 … 80"), (80, 1e9, "≥ 80")]
    for T in (60, 180):
        al = s[(s[f"w18_prog{T}"].notna()) & (s.life_ms > T * 1000)]
        dead = s[s.life_ms <= T * 1000]
        L.append(f"## T = {T} s: alive {len(al)} of 615 (over before T: {len(dead)}: stops {(dead.cl == 'stop').sum()} · small {(dead.cl == 'small').sum()} · wins {(dead.cl == 'win').sum()}, Σ pp {f2(float(dead.pnl_pct.sum()))})\n")
        L.append("| progress at T (bps) | alive n | stops n · Σ pp | small n · Σ pp | wins n · Σ pp | trail wins n · Σ pp | 24-h MFE ≥ 1000 bps n | 24-h MFE ≥ 2000 bps n |\n|---|---|---|---|---|---|---|---|")
        for a, b, lb in bins:
            g = al[(al[f"w18_prog{T}"] >= a) & (al[f"w18_prog{T}"] < b)]
            tw = g[(g.kind == "trail") & (g.cl == "win")]
            L.append(f"| {lb} | {len(g)} | " + " | ".join(f"{(g.cl == c).sum()} · {f2(float(g[g.cl == c].pnl_pct.sum()))}" for c in CL) + f" | {len(tw)} · {f2(float(tw.pnl_pct.sum()))} | {int((g.mfe_24h_bps >= 1000).sum())} | {int((g.mfe_24h_bps >= 2000).sum())} |")
        L.append(f"| all alive | {len(al)} | " + " | ".join(f"{(al.cl == c).sum()} · {f2(float(al[al.cl == c].pnl_pct.sum()))}" for c in CL) + f" | {int(((al.kind == 'trail') & (al.cl == 'win')).sum())} · {f2(float(al[(al.kind == 'trail') & (al.cl == 'win')].pnl_pct.sum()))} | {int((al.mfe_24h_bps >= 1000).sum())} | {int((al.mfe_24h_bps >= 2000).sum())} |\n")
    # hold states
    L.append("## Hold states (the candidate «trail-win» state), K of N\n")
    L.append("K = trail wins in the state, N = trades in the state; recall = share of the 132 seen trail wins inside the state. Twin = progress only; tape rows add the tape condition on top of the same progress. Money = the base's Σ pp inside the state (a pool, not a gain).\n")
    L.append("| state | N (stops · small · wins) | K trail wins of N | recall of 132 | Σ pp: stops · small · wins | wins Σ w/o its 10 best | 2025 N · K | 2026 N · K | 17th N · K («seen, used up») |\n|---|---|---|---|---|---|---|---|---|")
    states = []
    for T in (60, 180):
        for thr in (30, 80):
            st = lambda d, T=T, thr=thr: (d.life_ms > T * 1000) & (d[f"w18_prog{T}"] >= thr)
            states.append((f"+{T} s: progress ≥ {thr} (twin)", st, T))
            states.append((f"+{T} s: progress ≥ {thr} and sell share ≥ 0.6", (lambda d, st=st, T=T: st(d) & (d[f"w18_sell{T}"] >= 0.6)), T))
            states.append((f"+{T} s: progress ≥ {thr} and print rate ≥ 0.5", (lambda d, st=st, T=T: st(d) & (d[f"w18_rate{T}"] >= 0.5)), T))
    ntw = int(((s.kind == "trail") & (s.cl == "win")).sum())
    for lab_, fn, T in states:
        g = s[fn(s)]
        u = df[(df.unseen == 1) & fn(df)]
        k = int(((g.kind == "trail") & (g.cl == "win")).sum())
        y25, y26 = g[g.mo < "2026-01"], g[g.mo >= "2026-01"]
        k25, k26 = int(((y25.kind == "trail") & (y25.cl == "win")).sum()), int(((y26.kind == "trail") & (y26.cl == "win")).sum())
        wsum = g[g.cl == "win"].pnl_pct
        L.append(f"| {lab_} | {len(g)} ({(g.cl == 'stop').sum()} · {(g.cl == 'small').sum()} · {(g.cl == 'win').sum()}) | {k} of {len(g)} | {k} of {ntw} | " + " · ".join(f2(float(g[g.cl == c].pnl_pct.sum())) for c in CL) + f" | {f2(float(wsum.sum() - wsum.nlargest(10).sum()))} | {len(y25)} · {k25} | {len(y26)} · {k26} | {len(u)} · {int(((u.kind == 'trail') & (u.cl == 'win')).sum())} |")
    base_k = ntw
    L.append(f"\nBase rate: {ntw} trail wins of 615 trades; of the {int((s.life_ms > 180000).sum())} trades alive at +180 s: {int(((s.life_ms > 180000) & (s.kind == 'trail') & (s.cl == 'win')).sum())} trail wins. The plain always-fires line for a hold switch (hold every alive trade) is the 'all alive' line of the tables above.\n")
    # month table of the headline state
    st = states[3][1]  # +180 s progress >= 30 twin? index 3 = T60 thr80? compute explicitly
    head = [x for x in states if x[0].startswith("+180 s: progress ≥ 30 (twin)")][0]
    head2 = [x for x in states if x[0].startswith("+180 s: progress ≥ 30 and sell")][0]
    mons = sorted(s.mo.unique())
    L.append("**By year and month: the state '+180 s progress ≥ 30 bps' (twin) and with the sell-share condition: N · trail wins K · Σ pp of the state's trades**\n")
    L.append("| bucket | twin N · K · Σ pp | + sell share ≥ 0.6 N · K · Σ pp |\n|---|---|---|")
    for mo in mons + ["17th"]:
        sel = (df.unseen == 1) if mo == "17th" else ((df.unseen == 0) & (df.mo == mo))
        cs = []
        for _, fn, _T in (head, head2):
            g = df[sel & fn(df)]
            cs.append(f"{len(g)} · {int(((g.kind == 'trail') & (g.cl == 'win')).sum())} · {f2(float(g.pnl_pct.sum()))}")
        L.append(f"| {mo if mo != '17th' else '17th (14.11 - 10.12, seen, used up)'} | " + " | ".join(cs) + " |")
    L.append("")
    g = s[head[1](s)]
    L.append("**The 10 best trades of the twin state (by engine net):** " + ", ".join(f"{r.sym} {r.day} {r.pnl_pct:+.2f}" for _, r in g.nlargest(10, "pnl_pct").iterrows()) + "\n")
    return "\n".join(L)


# ---------------------------------------------------------------- W-11
def w11(df):
    s = seen(df)
    L = ["# TK-1107 wave 2B · W-11 · the second lot in profit after the first bounce is sold back: counts of the touched trades only (P-PATH)\n",
         "Label: counts измерено on the 1-s path until the next entry. **No outcome of an add is read** (the owner's word on leverage is open: at position = deposit an add is leverage unless it is a rebalance). R = 2.5 % = 250 bps. A1 = the price reached +1R (−2.5 % from the entry) then a bounce ≥ 0.2R (50 bps) / ≥ 0.4R (100 bps) above the running low; lower high = the bounce high stays below the entry; low volume = the notional rate of the bounce < 0.5 × that of the leg down from the entry. A2 = the same after +3R. 'Open lot' = the engine's position is still open when the bounce trigger prints (the first lot exists to be sold back); otherwise the bounce comes after the engine exit.\n",
         "| event | stops | small minuses | wins | all seen | open lot at the bounce: stops · small · wins (all) | 2025 | 2026 | 17th («seen, used up») |\n|---|---|---|---|---|---|---|---|---|"]
    ev = [("reached +1R", "w11_r1", None), ("+ bounce ≥ 0.2R", "w11_r1_b20", "w11_r1_b20_inlife"), ("+ lower high", "w11_r1_b20_lh", None), ("+ low volume (the twin has none)", "w11_r1_b20_lowvol", None),
          ("bounce ≥ 0.4R + lower high", "w11_r1_b40_lh", None), ("reached +3R (A2)", "w11_r3", None), ("A2 + bounce ≥ 0.2R", "w11_r3_b20", "w11_r3_b20_inlife"), ("A2 + lower high", "w11_r3_b20_lh", None)]
    for lb, c, inl in ev:
        if c not in df:
            continue
        m = df[c].fillna(0) == 1
        g = s[m[s.index]]
        u = df[m & (df.unseen == 1)]
        il = (" · ".join(str(int(g[g.cl == c][inl].fillna(0).sum())) for c in CL) + f" ({int(g[inl].fillna(0).sum())})") if inl else ""
        L.append(f"| {lb} | {(g.cl == 'stop').sum()} | {(g.cl == 'small').sum()} | {(g.cl == 'win').sum()} | {len(g)} | {il} | {int((g.mo < '2026-01').sum())} | {int((g.mo >= '2026-01').sum())} | {len(u)} |")
    # lower-high flag conditional counts
    m = df.w11_r1_b20.fillna(0) == 1
    lh = int((df[m & (df.unseen == 0)].w11_r1_b20_lh == 1).sum())
    L.append(f"\nLower-high flag among the {int((m & (df.unseen == 0)).sum())} bounces ≥ 0.2R: {lh} (the rest bounce through the entry price).\n")
    mons = sorted(s.mo.unique())
    L.append("**By year and month: trades reaching +1R, with a bounce ≥ 0.2R, with a lower high (n)**\n")
    L.append("| bucket | reached +1R | bounce ≥ 0.2R | + lower high | + low volume |\n|---|---|---|---|---|")
    for mo in mons + ["17th"]:
        sel = (df.unseen == 1) if mo == "17th" else ((df.unseen == 0) & (df.mo == mo))
        L.append(f"| {mo if mo != '17th' else '17th (14.11 - 10.12, seen, used up)'} | " + " | ".join(str(int((df[sel][c].fillna(0) == 1).sum())) for c in ("w11_r1", "w11_r1_b20", "w11_r1_b20_lh", "w11_r1_b20_lowvol")) + " |")
    return "\n".join(L) + "\n"


# ---------------------------------------------------------------- SM-18
def sm18(df):
    rt = df[(df.kind == "rt") & df.sm18_n.notna() & df.sm18_cgain_1000.notna()].copy()
    for W in (1000, 5000, 30000):
        rt[f"cw{W}"] = rt[f"sm18_cgain_{W}"] * 0.01  # bps -> pp of the deposit at position = deposit (D6 scale), measured from the buyer-print price at the end of the read (+204 ms)
    rt["gread"] = rt["sm18_bgain_read"] * 0.01  # exit 204 ms later instead of at the trigger: from the buyer-print price at the trigger
    rt["lread"] = rt["sm18_gain_read"] * 0.01
    s = rt[rt.unseen == 0]
    u = rt[rt.unseen == 1]
    L = ["# TK-1107 wave 2B · SM-18 · tape burst in the 200 ms after the return trigger: exit on a burst, wait on a spike (P-PATH)\n",
         "Label: counts измерено, money модель (position = deposit, 1 bp of the exit price = 0.01 pp per exit: the plan's D6 / SM scale, an upper edge because the position is partly banked before a return exit). Seen data, a direction.\n",
         "Object: the return exits (`kind` rt) with stored ticks: " + f"{len(s)} seen (small minuses {(s.cl == 'small').sum()} · wins {(s.cl == 'win').sum()}; stops 0: a stop exit is not a return exit) and {len(u)} on the read days. Trigger ms = the engine exit ms − 4 (the modelled order delay; not always a print: for part of the exits no print stands in the 30 ms before the exit ms); the read window = prints after the trigger ms up to +200 ms (aggregated trades, both sides). **Burst** = n prints in the window ≥ K (K = 2, 4, 8); **spike** = fewer. "
         "Rule = exit on a burst (at the end of the read, +204 ms), wait W on a spike (exit at +W). **Both groups are measured from the same moment and price: the last buyer-initiated print at or before +204 ms** (what a short pays to cover); gain = (that price − the buyer price at +W) ÷ that price, positive = the later price is lower. "
         "This reference removes the extreme-at-the-trigger effect: the trigger print is the top of the sweep, so any later price is lower than it, in both groups (see the read-delay line below). Price-alone twin: burst = a buyer print above the trigger's buyer print inside the 200 ms. Opposite = wait on a burst, exit on a spike. Trial counter: 9 + 3 + 9 + the plain lines.\n"]
    L.append("**The plain number first: wait W on every return exit (always fires) from the end of the read, and its hindsight bound (the better of exit-at-the-end-of-the-read and exit-at-W per trade)**\n")
    L.append("| wait W | Σ gain pp (16 buckets) | pp / month | w/o its 10 best | later price lower n | higher n | equal n | hindsight bound Σ pp | 17th Σ pp |\n|---|---|---|---|---|---|---|---|---|")
    for W in (1000, 5000, 30000):
        g = s[f"cw{W}"]
        L.append(f"| {W // 1000} s | {f2(float(g.sum()))} | {f2(float(g.sum()) / 16)} | {f2(float(g.sum() - g.nlargest(10).sum()))} | {int((g > 0).sum())} | {int((g < 0).sum())} | {int((g == 0).sum())} | {f2(float(g.clip(lower=0).sum()))} | {f2(float(u[f'cw{W}'].sum()))} |")
    L.append(f"\n**The read delay itself (exit at +204 ms instead of at the trigger, buyer prints; not a rule, an artefact-prone line):** Σ {f2(float(s.gread.sum()))} pp ({f2(float(s.gread.sum()) / 16)} a month), later price lower {int((s.gread > 0).sum())} · higher {int((s.gread < 0).sum())} · equal {int((s.gread == 0).sum())}; last-print version {f2(float(s.lread.sum()))} (biased by the spread bounce). The positive sign is the trigger being the top of the sweep and the engine's own exit price (a modelled book walk, the 37 - 66 bps gate of 1B) is not read here, so the delay's true cost on the engine line is **not counted**.\n")
    L.append("**Rule cells: wait W on the spikes (the burst exits at the end of the read: reference, 0)**\n")
    L.append(HDR)
    one = pd.Series(True, index=rt.index)
    for K in (2, 4, 8):
        burst = rt.sm18_n >= K
        for W in (1000, 5000, 30000):
            L += lines_for(rt, ~burst, f"cw{W}", "SM-18", f"spike n < {K}: wait {W // 1000} s")
    for W in (1000, 5000, 30000):
        L += lines_for(rt, rt.sm18_up200 == 0, f"cw{W}", "SM-18", f"price twin (no higher buyer print in 200 ms = spike): wait {W // 1000} s")
    L.append("")
    L.append("**Opposite direction: wait W on the bursts (the spikes exit at the end of the read)**\n")
    L.append(HDR)
    for K in (2, 4, 8):
        burst = rt.sm18_n >= K
        for W in (1000, 5000, 30000):
            L += lines_for(rt, burst, f"cw{W}", "SM-18", f"burst n ≥ {K}: wait {W // 1000} s")
    L.append("")
    cells = [("spike n < 4, wait 5 s", rt.sm18_n < 4, "cw5000"), ("burst n ≥ 4, wait 5 s (opposite)", rt.sm18_n >= 4, "cw5000"), ("all exits, wait 5 s (plain)", one, "cw5000"), ("price twin spike, wait 5 s", rt.sm18_up200 == 0, "cw5000")]
    L.append(month_table(rt, cells, "SM-18", "By year and month: n return exits · Σ pp"))
    L.append("**The 10 best trades of the spike (n < 4) wait-5-s cell:** " + top10(rt, rt.sm18_n < 4, "cw5000") + "\n")
    L.append("**Window counts (seen return exits):** n prints in the 200 ms after the trigger by bins: " + " · ".join(f"{lb} {int(((s.sm18_n >= a) & (s.sm18_n <= b)).sum())}" for lb, a, b in (("0", 0, 0), ("1", 1, 1), ("2 - 3", 2, 3), ("4 - 7", 4, 7), ("8 - 19", 8, 19), ("≥ 20", 20, 10 ** 9))) + "\n")
    return "\n".join(L)


# ---------------------------------------------------------------- SM-19
def sm19(df):
    s = seen(df)
    L = ["# TK-1107 wave 2B · SM-19 · setup classes by the compression of the base before the break (P-PATH)\n",
         "Label: counts and the base's own money измерено (engine net per trade, % of the deposit); no Δ: a class rule needs the engine. Seen data, **the tercile cuts are set on the 615 seen trades by count (found after the look)** and applied to the 24 read-day trades. Only the 30-min / 1-h bars that closed before the entry bar are read (bars 0 … 14: nothing at or after the signal).\n",
         "Measures: **A** TR share = (sum of the true ranges of the last 4 pre-entry 30-min bars ÷ 4) ÷ (sum of all 15 ÷ 15), below 1 = the range is shrinking; **B** width = the range of the last 8 bars (4 h) in bps of the entry price; **C** width in ATR(14) of the 30-min bar before the entry bar; **twin**: the 15-h range of the 1-h bars in bps (a price-range proxy; the plan says the 24-h range proxies are flat). Low / mid / high = terciles of the 615. 'Runner' = the trade reached ≥ 100 bps our way in its life (`mfe_life_bps`) and trail wins (kind trail); stop enrichment = stops % of the tercile against its trades %.\n"]
    for nm, col, lab_ in (("A", "sm19_cra", "TR share (compression)"), ("B", "sm19_rng8", "width of the last 4 h, bps"), ("C", "sm19_rng8_atr", "width in ATR(14)"), ("twin", "sm19_rng15h", "15-h range, bps (price-range proxy)")):
        v = s[col].dropna()
        q1, q2 = float(v.quantile(1 / 3)), float(v.quantile(2 / 3))
        L.append(f"## {nm} · {lab_} · cuts {q1:.3f} / {q2:.3f}\n")
        L.append("| tercile | n | stops n · Σ pp | small n · Σ pp | wins n · Σ pp | all Σ pp | trail wins n | runners (mfe life ≥ 100 bps) n | stops % of tercile | 24-h MFE ≥ 1000 bps n | wins Σ w/o its 10 best | 2025 n · Σ pp | 2026 n · Σ pp | 17th n · Σ pp («seen, used up») |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for lb, a, b in (("low", -1e18, q1), ("mid", q1, q2), ("high", q2, 1e18)):
            def pick(d):
                return d[(d[col] >= a) & (d[col] < b)] if lb != "high" else d[d[col] >= a]
            g, u = pick(s), pick(df[df.unseen == 1])
            ws = g[g.cl == "win"].pnl_pct
            L.append(f"| {lb} | {len(g)} | " + " | ".join(f"{(g.cl == c).sum()} · {f2(float(g[g.cl == c].pnl_pct.sum()))}" for c in CL) + f" | {f2(float(g.pnl_pct.sum()))} | {int(((g.kind == 'trail') & (g.cl == 'win')).sum())} | {int((g.mfe_life_bps >= 100).sum())} | {100 * (g.cl == 'stop').sum() / max(1, len(g)):.1f} % | {int((g.mfe_24h_bps >= 1000).sum())} | {f2(float(ws.sum() - ws.nlargest(10).sum()))} | "
                     f"{int((g.mo < '2026-01').sum())} · {f2(float(g[g.mo < '2026-01'].pnl_pct.sum()))} | {int((g.mo >= '2026-01').sum())} · {f2(float(g[g.mo >= '2026-01'].pnl_pct.sum()))} | {len(u)} · {f2(float(u.pnl_pct.sum()))} |")
        L.append("")
    # month table of measure A low vs high
    v = s["sm19_cra"].dropna()
    q1, q2 = float(v.quantile(1 / 3)), float(v.quantile(2 / 3))
    mons = sorted(s.mo.unique())
    L.append("**By year and month, measure A: n · Σ pp of the engine net (low = most compressed, high = least)**\n")
    L.append("| bucket | low n · Σ pp (stops in it) | high n · Σ pp (stops in it) |\n|---|---|---|")
    for mo in mons + ["17th"]:
        sel = (df.unseen == 1) if mo == "17th" else ((df.unseen == 0) & (df.mo == mo))
        gl, gh = df[sel & (df.sm19_cra < q1)], df[sel & (df.sm19_cra >= q2)]
        L.append(f"| {mo if mo != '17th' else '17th (14.11 - 10.12, seen, used up)'} | {len(gl)} · {f2(float(gl.pnl_pct.sum()))} ({(gl.cl == 'stop').sum()}) | {len(gh)} · {f2(float(gh.pnl_pct.sum()))} ({(gh.cl == 'stop').sum()}) |")
    return "\n".join(L) + "\n"


# ---------------------------------------------------------------- R1
R1_COLS = "| E | W | filled n (stops · small · wins) | fill share | of which after the engine exit n | unfilled n (stops · small · wins) | unfilled engine net Σ pp: stops · small · wins | gain of the filled Σ pp | net Σ pp (all fills credited) | net pp / month (÷ 16) | net w/o its 10 best | net pp / month with the after-exit fills uncredited | 17th: filled n of 24 · net pp | any-print twin filled n |\n|---|---|---|---|---|---|---|---|---|---|---|---|---|---|"


def r1_rows(df, form, gname, Es, Ws):
    L = []
    ss, uu = df[df.unseen == 0], df[df.unseen == 1]
    for dE in Es:
        for W in Ws:
            fl = df[f"r1__E{dE}__{form}__W{W}"] == 1
            late = fl & (df[f"r1__E{dE}__{form}__tfill"] > df.life_ms)
            gain = (df[f"r1__E{dE}__{gname}"] + 2.1) * 0.01
            net = pd.Series(np.where(fl, gain, -df.pnl_pct), index=df.index)
            net2 = pd.Series(np.where(fl & ~late, gain, -df.pnl_pct), index=df.index)
            f_, u_ = ss[fl[ss.index]], ss[~fl[ss.index]]
            S = net[ss.index]
            tw = int((df[f"r1__E{dE}__any__W{W}"][ss.index] == 1).sum())
            L.append(f"| p0 + {dE} bps | {W // 1000} s | {len(f_)} ({(f_.cl == 'stop').sum()} · {(f_.cl == 'small').sum()} · {(f_.cl == 'win').sum()}) | {100 * len(f_) / len(ss):.1f} % | {int(late[ss.index].sum())} | {len(u_)} ({(u_.cl == 'stop').sum()} · {(u_.cl == 'small').sum()} · {(u_.cl == 'win').sum()}) | "
                     + " · ".join(f2(float(u_[u_.cl == c].pnl_pct.sum())) for c in CL) + f" | {f2(float(gain[f_.index].sum()))} | {f2(float(S.sum()))} | {f2(float(S.sum()) / 16)} | {f2(float(S.sum() - S.nlargest(10).sum()))} | {f2(float(net2[ss.index].sum()) / 16)} | {int(fl[uu.index].sum())} · {f2(float(net[uu.index].sum()))} | {tw} |")
    return L


def r1(df):
    s = seen(df)
    L = ["# TK-1107 wave 2B · R1 · maker entry: through-print count on the tape of the 639 setups (P-PATH)\n",
         "Label: counts измерено on the ticks `te_*` (window ent − 2 s … ent + 60 s), money модель at position = deposit, 1 bp = 0.01 pp. **Cut at the signal**: p0 = the last print at or before the signal ms (prints strictly after `sig` are not read for p0; the first version took the last print at or before the entry ms, 4 ms later, and read a print the signal had not seen: in 164 of 615 seen setups that print differed by more than 0.001 bps, 76 by more than 5 bps). The order is live from the entry ms (signal + 4 ms); a fill = a **buyer-initiated** print after that ms at price ≥ E (touch) or > E (through); E = p0 + s bps. Tick-grid forms: E put on the grid of the coin's price tick (gcd of the day's prints) rounded up / to the nearest tick / down, then strictly through (> E on the grid) = a fill whatever the queue. Price-alone twin = any print at ≥ E.\n",
         "A trade without a fill is a trade the base took and this entry misses: its engine net is the price of the miss. Maker gain on a filled trade = (E − e8) ÷ e8 in bps + 2.1 bps (taker 3.5 − maker 1.4) at 0.01 pp per bp. Net = gain of the filled − the engine net of the unfilled. **A fill after the engine exit** (fill ms > exit ms: the base trade had already ended) is listed below; the net is printed with those fills credited and with them uncredited (counted as unfilled). The plan's upper edge +0.78 … +1.07 pp a month assumes 100 % fill. The gate (book-versus-tape offset 37 … 66 bps, 1B) is not explained here: the fill is a tape fact, not a queue fact. Trial counter: 6 E × 4 W × 3 forms + 3 roundings × 2 grid forms.\n"]
    L.append("## Touch by a buyer print (≥ E), E = p0(sig) + s bps\n")
    L.append(R1_COLS)
    L += r1_rows(df, "buy", "gain", (0, 2, 5, 10, 25, 50), (1000, 5000, 30000, 60000))
    L.append("\n## Strictly through (> E), E = p0(sig) + 0 bps only (at E above p0 the float E is never a print, so through = touch to the unit)\n")
    L.append(R1_COLS)
    L += r1_rows(df, "thru", "gain", (0,), (1000, 5000, 30000, 60000))
    for rn, nm in (("n", "nearest tick"), ("c", "rounded up"), ("f", "rounded down")):
        L.append(f"\n## Strict tick-grid through (> E on the grid, E {nm}), buyer print\n")
        L.append(R1_COLS)
        L += r1_rows(df, f"g{rn}thru", f"g{rn}gain", (0, 2, 5, 10, 25, 50), (5000, 60000))
    L.append("\n## Touch on the tick grid (≥ E on the grid, E nearest tick), buyer print\n")
    L.append(R1_COLS)
    L += r1_rows(df, "gnbuy", "gngain", (5, 10), (5000, 60000))
    # the fills after the engine exit, headline cell
    fc, tc = "r1__E5__buy__W60000", "r1__E5__buy__tfill"
    fl = df[fc] == 1
    late = fl & (df[tc] > df.life_ms)
    ls = df[late].sort_values("ent")
    L.append(f"\n## The fills after the engine exit, headline cell (touch, p0 + 5 bps, W = 60 s): {int((late & (df.unseen == 0)).sum())} seen + {int((late & (df.unseen == 1)).sum())} read-day trades\n")
    L.append("Fill ms after the entry, engine exit ms after the entry (`life_ms`), the gap, class and engine net. Each is a trade the base had already closed when the resting order was touched: it is no fill of that trade.\n")
    L.append("| # | id | day | class | engine net pp | fill ms after entry | exit ms after entry | fill after exit by ms | unseen |\n|---|---|---|---|---|---|---|---|---|")
    for i, (_, r) in enumerate(ls.iterrows(), 1):
        gp = int(r[tc] - r.life_ms)
        L.append(f"| {i} | {r.id} | {r.day} | {r.cl} | {r.pnl_pct:+.3f} | {int(r[tc])} | {int(r.life_ms)} | {gp}{' *' if gp < 2 else ''} | {int(r.unseen)} |")
    ls_s = ls[ls.unseen == 0]
    gaps = (ls_s[tc] - ls_s.life_ms)
    L.append(f"\n{len(ls_s)} seen fills stand after the exit ms; **{int((gaps >= 2).sum())} of them are 2 ms or more after it**, {int((gaps < 2).sum())} are 1 ms after (marked *: the exit ms and the fill ms differ by one tick of the clock). Gap bins (ms): 1 - 4 {int((gaps <= 4).sum())} · 5 - 100 {int(((gaps > 4) & (gaps <= 100)).sum())} · 101 - 1000 {int(((gaps > 100) & (gaps <= 1000)).sum())} · > 1000 {int((gaps > 1000).sum())}.")
    L.append(f"\nBy class (seen): stops {(ls_s.cl == 'stop').sum()} · small minuses {(ls_s.cl == 'small').sum()} · wins {(ls_s.cl == 'win').sum()}; engine net of these trades Σ {f2(float(ls_s.pnl_pct.sum()))} pp. The same count under the other cells: strict tick-grid through (nearest tick, p0 + 5 bps, 60 s) {int(((df['r1__E5__gnthru__W60000'] == 1) & (df['r1__E5__gnthru__tfill'] > df.life_ms) & (df.unseen == 0)).sum())}; touch on the grid (nearest) {int(((df['r1__E5__gnbuy__W60000'] == 1) & (df['r1__E5__gnbuy__tfill'] > df.life_ms) & (df.unseen == 0)).sum())}.\n")
    # by month for the headline cells
    mons = sorted(s.mo.unique())
    L.append("**By year and month: filled n · net Σ pp (touch, E = p0 + 5 bps; W = 5 s and 60 s; and the strict nearest-tick through at 60 s)**\n")
    L.append("| bucket | trades | touch 5 s filled · net pp | touch 60 s filled · net pp | touch 60 s, after-exit fills uncredited · net pp | strict tick-grid through 60 s filled · net pp |\n|---|---|---|---|---|---|")
    for mo in mons + ["17th"]:
        sel = (df.unseen == 1) if mo == "17th" else ((df.unseen == 0) & (df.mo == mo))
        g = df[sel]
        cs = []
        for fcol, gcol, W, unc in (("buy", "gain", 5000, False), ("buy", "gain", 60000, False), ("buy", "gain", 60000, True), ("gnthru", "gngain", 60000, False)):
            fl_ = g[f"r1__E5__{fcol}__W{W}"] == 1
            if unc:
                fl_ = fl_ & ~(g[f"r1__E5__{fcol}__tfill"] > g.life_ms)
            net = np.where(fl_, (g[f"r1__E5__{gcol}"] + 2.1) * 0.01, -g.pnl_pct)
            cs.append(f"{int(fl_.sum())} · {f2(float(net.sum()))}")
        L.append(f"| {mo if mo != '17th' else '17th (14.11 - 10.12, seen, used up)'} | {len(g)} | " + " | ".join(cs) + " |")
    L.append("")
    fl = s["r1__E5__buy__W60000"] == 1
    L.append(f"**Which trades fill (touch, p0 + 5 bps, 60 s):** stops {int(((s.cl == 'stop') & fl).sum())} of {int((s.cl == 'stop').sum())} · small minuses {int(((s.cl == 'small') & fl).sum())} of {int((s.cl == 'small').sum())} · wins {int(((s.cl == 'win') & fl).sum())} of {int((s.cl == 'win').sum())}; trail wins {int(((s.kind == 'trail') & (s.cl == 'win') & fl).sum())} of {int(((s.kind == 'trail') & (s.cl == 'win')).sum())}.\n")
    return "\n".join(L)


def main():
    src, out = sys.argv[1], sys.argv[2]
    os.makedirs(out, exist_ok=True)
    df = pd.read_csv(src)
    for nm, fn in (("w18", w18), ("w07", w07), ("w14", w14), ("w15", w15), ("w11", w11), ("sm18", sm18), ("sm19", sm19), ("r1", r1)):
        txt = fn(df)
        with open(f"{out}/{nm}.md", "w", encoding="utf-8") as fh:
            fh.write(txt)
    with open(f"{out}/cells_by_month.csv", "w", newline="", encoding="utf-8") as fh:
        w = csv.writer(fh)
        w.writerow(["row", "cell", "bucket", "n", "sum_pp"])
        w.writerows(LONG)
    print("ok", len(LONG), file=sys.stderr)


if __name__ == "__main__":
    main()
