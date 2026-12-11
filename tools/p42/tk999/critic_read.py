#!/usr/bin/env python3
"""TK-999 critic (Fable): own read of the engine batch of the stuck-busy exit (rows of /data/tk999/p/run, read only).

  python3 -I critic_read.py <run root> <out.txt> [<TK-996 critic-rows.json>]        (srv, unit tk999c-read)

Rows through ev_tape.load_cell (the loader of TK-985 / TK-998: money = engine net x 5 on 2 500 $, % of the deposit = pnl / 25, first-come flag `fc`); every number below is recomputed
here, nothing is taken from the executor's report. Cut at 13.11.2026 as the executor (2025 = 5 months, 2026 = 11). Sections:
 1 pp a month of every cell, deltas against the same cell without the rule and against the 2,5 % base, by line-year and over the 16 months with a day-block 90 % interval;
 2 shape of the month series (months >= 3 %, minus months, worst month, month Sharpe, stops a month, days to a new high, streaks, worst trade);
 3 the 16 months side by side (base, the owner's cell, the best rule cells, the no-rule twins);
 4 gate G-eng (rule exits not before 61 s; the second trade of a level after the first one's exit and within 60 min; where the re-entry fills against the first entry);
 5 the tail trades of the 10 % stop and the base stops: what the rule did to each;
 6 engine fires against the tape model of the TK-996 critic, trade by trade (is anything dropped by «no quantity»);
 7 a count on the engine's own rows: the same exit only when the short stands X bps or more against us at the exit (seen data, slots not re-run: a size, not a proof).
"""
from __future__ import annotations

import collections
import csv
import datetime as dt
import json
import sys

import numpy as np

sys.path.insert(0, "/data/tk985/code-s1b-a3")
import ev_tape as T  # noqa: E402

LAST_DAY = "2026-11-13"
MONTHS = {"2025": 5.0, "2026": 11.0}
LINES = {"K0N": {"2p5_1": "x_e25_cn", "2p5_2": "cn_s2p5_m2", "10_1": "cn_s10p0_m1", "10_2": "cn_s10p0_m2"},
         "K5N": {"2p5_1": "k5n_e25", "2p5_2": "k5_s2p5_m2", "10_1": "k5_s10p0_m1", "10_2": "k5_s10p0_m2"}}
SUF = {"off": "", "sk": "_sk", "sk1": "_sk1", "sk2": "_sk2", "sk1c": "_sk1c", "sk2c": "_sk2c"}
VER = ("sk", "sk1", "sk2")
LAB = {"2p5_1": "2,5 % + base take", "2p5_2": "2,5 % + far take", "10_1": "10 % + base take", "10_2": "10 % + far take"}
L: list[str] = []
P = L.append
ALLMO: list[str] = []
_SB: dict = {}


def day_of(ms: int) -> str:
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).date().isoformat()


def per_of(r: dict) -> str:
    return "2025" if r["mo"] < "2026" else "2026"


def pc(r: dict) -> float:
    return r["pnl"] / 25.0


def longest(flags) -> int:
    best = cur = 0
    for f in flags:
        cur = cur + 1 if f else 0
        best = max(best, cur)
    return best


def daily(rows: list, lo: str, hi: str) -> np.ndarray:
    d0, d1 = dt.date.fromisoformat(lo), dt.date.fromisoformat(hi)
    a = np.zeros((d1 - d0).days + 1)
    for x in rows:
        i = (dt.date.fromisoformat(day_of(x["ext"])) - d0).days
        a[min(max(i, 0), len(a) - 1)] += pc(x)
    return a


def boot(d: np.ndarray, months: float, seed: int = 999) -> tuple:
    rng = np.random.default_rng(seed)
    idx = rng.integers(0, len(d), size=(4000, len(d)))
    s = d[idx].sum(axis=1) / months
    return float(np.percentile(s, 5)), float(np.percentile(s, 95))


def month_series(rows: list) -> dict:
    mo = collections.OrderedDict()
    for m in ALLMO:
        sel = [x for x in rows if x["mo"] == m]
        mo[m] = dict(net=sum(pc(x) for x in sel), n=len(sel), st=sum(1 for x in sel if x["kind"] == "stop"), stp=sum(pc(x) for x in sel if x["kind"] == "stop"),
                     sm=sum(1 for x in sel if x["kind"] != "stop" and x["pnl"] <= 0), smp=sum(pc(x) for x in sel if x["kind"] != "stop" and x["pnl"] <= 0),
                     w=sum(1 for x in sel if x["pnl"] > 0 and x["kind"] != "stop"), wp=sum(pc(x) for x in sel if x["pnl"] > 0 and x["kind"] != "stop"),
                     big=sum(1 for x in sel if pc(x) <= -1.0))
    return mo


def shape(rows: list, mos: list) -> dict:
    ms = month_series(rows)
    v = np.array([ms[m]["net"] for m in mos])
    rr = [x for x in rows if x["mo"] in mos]
    ordx = sorted(rr, key=lambda x: x["ext"])
    d = daily(rr, mos[0] + "-01", LAST_DAY if mos[-1] == "2026-11" else "2025-12-31")
    cum = np.cumsum(d)
    hi, last, gap = 0.0, -1, 0
    for i, c in enumerate(cum):
        if c > hi + 1e-12:
            gap, hi, last = max(gap, i - last), c, i
    gap = max(gap, len(cum) - 1 - last)
    dd = float((np.maximum.accumulate(np.concatenate([[0.0], cum])) - np.concatenate([[0.0], cum])).max())
    wins = [pc(x) for x in rr if x["pnl"] > 0]
    loss = [pc(x) for x in rr if x["pnl"] <= 0]
    return dict(mean=float(v.mean()), sd=float(v.std(ddof=1)), sh=float(v.mean() / v.std(ddof=1)) if v.std(ddof=1) > 0 else 0.0, m3=int((v >= 3.0).sum()), neg=int((v < 0).sum()), worst=float(v.min()),
                best=float(v.max()), stops=sum(ms[m]["st"] for m in mos), stmax=max(ms[m]["st"] for m in mos), big=sum(ms[m]["big"] for m in mos), bigmax=max(ms[m]["big"] for m in mos),
                rehigh=gap, dd=dd, srow=longest(x["kind"] == "stop" for x in ordx), mrow=longest(x["pnl"] <= 0 for x in ordx), n=len(rr),
                wr=100.0 * len(wins) / max(1, len(rr)), rrr=float(np.mean(wins) / abs(np.mean(loss))) if wins and loss else 0.0, wt=min((pc(x) for x in rr), default=0.0),
                t25=sum(1 for x in rr if pc(x) < -2.5), dsh=float(d.mean() / d.std(ddof=1) * np.sqrt(365)) if d.std(ddof=1) > 0 else 0.0)


def key4(r: dict) -> tuple:
    return (r["w"], r["sym"], r["level"], r["sig"])


def sb_fills(root: str, cell: str) -> dict:
    """(w, sym, level, sig abs ms) -> (exit price e8 of lot 0 of the rule exit, decision ms abs, fill ms abs)."""
    if (root, cell) in _SB:
        return _SB[(root, cell)]
    out = _SB.setdefault((root, cell), {})
    for w, (t0, _lo, _hi) in T.WINDOWS.items():
        b = T.ms_of(t0)
        try:
            f = open(f"{root}/{w}/{cell}/short-orders.csv", encoding="utf-8")
        except OSError:
            continue
        for r in csv.DictReader(f):
            if r["role"] == "sb" and r["event"] == "fill" and r["lot"] == "0":
                out[(w, r["sym"], int(r["level"]), b + int(r["sig_ms"]))] = (int(r["px_e8"]), b + int(r["aux_ms"]), b + int(r["ms"]))
    return out


def main(root: str, outp: str, tape: str | None) -> None:
    global ALLMO
    allr, fc = {}, {}
    for line, d in LINES.items():
        for key, off in d.items():
            for rk, suf in SUF.items():
                a = [r for r in T.load_cell(root, off + suf) if r["day"] <= LAST_DAY]
                allr[(line, key, rk)] = a
                fc[(line, key, rk)] = [r for r in a if r["fc"]]
    ALLMO = sorted({r["mo"] for r in fc[("K0N", "2p5_1", "off")]})
    M25, M26 = [m for m in ALLMO if m < "2026"], [m for m in ALLMO if m >= "2026"]
    P(f"# TK-999 critic read. months {len(ALLMO)}: {ALLMO[0]} … {ALLMO[-1]} (2025 {len(M25)}, 2026 {len(M26)}); % of the deposit, position = deposit, first-come rows; pp a month = Σ / months")
    P("")

    def pp(c, per):
        return sum(pc(r) for r in fc[c] if per_of(r) == per) / MONTHS[per]

    def pp16(c):
        return sum(pc(r) for r in fc[c]) / 16.0

    # ---- 1
    P("## 1. pp a month and deltas (K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026 | 16 months K0N · K5N with the day-block 90 % interval of the 16-month delta)")
    P("")
    P("| cell | pp a month | Δ vs same off | Δ vs 2,5 % base | 16 mo Δ vs off K0N [90 %] · K5N [90 %] | 16 mo Δ vs base K0N · K5N |")
    P("|---|---|---|---|---|---|")
    for key in LAB:
        for rk in ("off",) + VER + ("sk1c", "sk2c"):
            a, b, c, e, g = [], [], [], [], []
            for line in LINES:
                for per in ("2025", "2026"):
                    a.append(pp((line, key, rk), per))
                    b.append(pp((line, key, rk), per) - pp((line, key, "off"), per))
                    c.append(pp((line, key, rk), per) - pp((line, "2p5_1", "off"), per))
                d = daily(fc[(line, key, rk)], "2025-08-01", LAST_DAY) - daily(fc[(line, key, "off")], "2025-08-01", LAST_DAY)
                lo, hi = boot(d, 16.0)
                e.append(f"{d.sum() / 16:+.2f} [{lo:+.2f}; {hi:+.2f}]")
                g.append(f"{pp16((line, key, rk)) - pp16((line, '2p5_1', 'off')):+.2f}")
            f4 = lambda v: " · ".join(f"{x:+.2f}" for x in v)  # noqa: E731
            P(f"| {LAB[key]} · {rk} | {f4(a)} | {f4(b)} | {f4(c)} | {' · '.join(e)} | {' · '.join(g)} |")
    P("")
    # ---- 2
    P("## 2. Shape of the month series (16 months; then 2025 / 2026): month mean % · month sd · month Sharpe (mean / sd) · months >= 3 % · minus months · worst month · stops n (max in a month) · trades <= -1 % n (max in a month) · trades < -2,5 % · worst trade % · days to a new high · max drawdown % · stops / minuses in a row · win rate · R:R · day Sharpe")
    P("")
    for line in LINES:
        P(f"### {line}")
        P("| cell | span | mean | sd | Sharpe m | m>=3 | m<0 | worst m | stops (max/mo) | <=-1 % (max/mo) | <-2,5 % | worst trade | re-high d | max dd | st / min row | WR | R:R | Sharpe d | trades |")
        P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
        for key in LAB:
            for rk in ("off",) + VER:
                for span, mos in (("16", ALLMO), ("2025", M25), ("2026", M26)):
                    s = shape(fc[(line, key, rk)], mos)
                    P(f"| {LAB[key]} · {rk} | {span} | {s['mean']:+.2f} | {s['sd']:.2f} | {s['sh']:.2f} | {s['m3']} | {s['neg']} | {s['worst']:+.2f} | {s['stops']} ({s['stmax']}) | {s['big']} ({s['bigmax']}) | {s['t25']} | {s['wt']:+.2f} | {s['rehigh']} | {s['dd']:.2f} | {s['srow']} / {s['mrow']} | {s['wr']:.0f} | {s['rrr']:.2f} | {s['dsh']:.2f} | {s['n']} |")
        P("")
    # ---- 3
    P("## 3. The 16 months side by side: net % (stops n · small minuses n · wins n)")
    P("")
    cols = (("2p5_1", "off"), ("2p5_1", "sk"), ("2p5_1", "sk1"), ("2p5_1", "sk2"), ("2p5_2", "off"), ("2p5_2", "sk1"), ("10_2", "off"), ("10_2", "sk"), ("10_1", "off"), ("10_1", "sk"))
    for line in LINES:
        P(f"### {line}")
        P("| month | " + " | ".join(f"{LAB[k]} · {r}" for k, r in cols) + " |")
        P("|---|" + "---|" * len(cols))
        ser = {c: month_series(fc[(line, c[0], c[1])]) for c in cols}
        for m in ALLMO:
            P(f"| {m} | " + " | ".join(f"{ser[c][m]['net']:+.2f} ({ser[c][m]['st']} · {ser[c][m]['sm']} · {ser[c][m]['w']})" for c in cols) + " |")
        P("| Σ | " + " | ".join(f"{sum(v['net'] for v in ser[c].values()):+.2f} ({sum(v['st'] for v in ser[c].values())} · {sum(v['sm'] for v in ser[c].values())} · {sum(v['w'] for v in ser[c].values())})" for c in cols) + " |")
        P("| Σ % by line | " + " | ".join(f"st {sum(v['stp'] for v in ser[c].values()):+.1f} · sm {sum(v['smp'] for v in ser[c].values()):+.1f} · w {sum(v['wp'] for v in ser[c].values()):+.1f}" for c in cols) + " |")
        P("")
    # ---- 4
    P("## 4. Gate G-eng (all rows of the cell, not only first-come)")
    P("")
    P("| cell | sb exits | decision − (ke + 61 s), ms: min · median · max | fill − decision, ms: median · p90 · max | sb in a no-rule cell | levels with 2 trades · with 3+ | first not sb | overlap (2nd entry before 1st exit) | gap exit → re-entry, min: min · median · max | re-entry entry price against the first entry, bps: p10 · median · p90 | re-entry against the level, bps: p10 · median · p90 (first entries: median) |")
    P("|---|---|---|---|---|---|---|---|---|---|---|")
    for line in LINES:
        for key in LAB:
            nsb_off = sum(1 for r in allr[(line, key, "off")] if r["kind"] == "sb")
            for rk in VER:
                cell = LINES[line][key] + SUF[rk]
                rows = allr[(line, key, rk)]
                fl = sb_fills(root, cell)
                dec, lag = [], []
                for r in rows:
                    if r["kind"] == "sb" and key4(r) in fl:
                        _px, dms, fms = fl[key4(r)]
                        dec.append(dms - ((r["ent"] // 1000) + 61) * 1000)
                        lag.append(fms - dms)
                nsb = sum(1 for r in rows if r["kind"] == "sb")
                g = collections.defaultdict(list)
                for r in rows:
                    g[(r["w"], r["sym"], r["level"])].append(r)
                two = [sorted(v, key=lambda x: x["ent"]) for v in g.values() if len(v) == 2]
                three = sum(1 for v in g.values() if len(v) > 2)
                notsb = sum(1 for v in two if v[0]["kind"] != "sb")
                ovl = sum(1 for v in two if v[1]["ent"] < v[0]["ext"])
                gaps = [(v[1]["ent"] - v[0]["ext"]) / 60000 for v in two]
                rel = [(v[1]["ent_px"] / v[0]["ent_px"] - 1) * 1e4 for v in two]
                lvl = [(v[1]["ent_px"] / v[1]["level_e8"] - 1) * 1e4 for v in two if v[1]["level_e8"]]
                lv1 = [(r["ent_px"] / r["level_e8"] - 1) * 1e4 for r in rows if r["level_e8"]]
                q = lambda a, p: f"{np.percentile(a, p):.1f}" if a else "—"  # noqa: E731
                P(f"| {cell} | {nsb} | {min(dec) if dec else '—'} · {q(dec, 50)} · {max(dec) if dec else '—'} | {q(lag, 50)} · {q(lag, 90)} · {max(lag) if lag else '—'} | {nsb_off} | {len(two)} · {three} | {notsb} | {ovl} | "
                  f"{q(gaps, 0)} · {q(gaps, 50)} · {q(gaps, 100)} | {q(rel, 10)} · {q(rel, 50)} · {q(rel, 90)} | {q(lvl, 10)} · {q(lvl, 50)} · {q(lvl, 90)} ({q(lv1, 50)}) |")
    P("")
    # ---- 5
    P("## 5. Trade by trade: the stops of the no-rule cells under the rule (first-come rows of the no-rule cell; the rule cells' ALL rows of the same level)")
    P("")
    for line in LINES:
        for key in ("10_2", "2p5_1"):
            off = [r for r in fc[(line, key, "off")] if r["kind"] == "stop"]
            P(f"### {line} · {LAB[key]}: {len(off)} stops, Σ {sum(pc(r) for r in off):+.2f} %")
            P("| coin · entry day | held s | no rule % | rule, no re-entry: kind % (held s, adverse bps at the exit) | + one re-entry: trades of the level | + re-entry + rule once more |")
            P("|---|---|---|---|---|---|")
            cnt = collections.Counter()
            saved = collections.Counter()
            for r in sorted(off, key=lambda x: x["ent"]):
                cellt = []
                for rk in VER:
                    fl = sb_fills(root, LINES[line][key] + SUF[rk]) if rk == "sk" else {}
                    same = sorted((x for x in allr[(line, key, rk)] if (x["w"], x["sym"], x["level"]) == (r["w"], r["sym"], r["level"])), key=lambda x: x["ent"])
                    if rk == "sk":
                        k = same[0]["kind"] if same else "none"
                        cnt[k] += 1
                        saved[k] += (sum(pc(x) for x in same) - pc(r))
                        adv = f", {(fl[key4(same[0])][0] / same[0]['ent_px'] - 1) * 1e4:+.0f} bps" if same and key4(same[0]) in fl else ""
                        cellt.append(" ; ".join(f"{x['kind']} {pc(x):+.2f} ({(x['ext'] - x['ent']) / 1000:.0f} s{adv}){'' if x['fc'] else ' [slot busy]'}" for x in same) or "no trade")
                    else:
                        cellt.append(" ; ".join(f"{x['kind']} {pc(x):+.2f}{'' if x['fc'] else ' [slot busy]'}" for x in same) or "no trade")
                P(f"| {r['sym'].replace('USDT', '')} {r['day']} | {(r['ext'] - r['ent']) / 1000:.0f} | {pc(r):+.2f} | {cellt[0]} | {cellt[1]} | {cellt[2]} |")
            P("")
            P(f"under the rule (no re-entry) the first trade of the level ends as: {dict(cnt)}; Σ change by that kind, %: " + ", ".join(f"{k} {v:+.2f}" for k, v in saved.items()))
            P("")
    # ---- 6
    if tape:
        P("## 6. Engine rule exits against the tape model of the TK-996 critic (S60 rows, flag `SELL` = busy selling on the 1-s tape), trade by trade, id = coin + signal ms")
        P("")
        tp = json.load(open(tape, encoding="utf-8"))["S60"]
        tfire = {x["id"]: x for x in tp if x.get("SELL")}
        tall = {x["id"]: x for x in tp}
        for line in LINES:
            eng = {f"{r['sym']}-{r['sig']}": r for r in fc[(line, "2p5_1", "sk")] if r["kind"] == "sb"}
            offm = {f"{r['sym']}-{r['sig']}": r for r in fc[(line, "2p5_1", "off")]}
            both = set(eng) & set(tfire)
            only_e = sorted(set(eng) - set(tfire))
            only_t = sorted(i for i in set(tfire) - set(eng) if i in offm)
            P(f"{line}: engine exits {len(eng)}, tape fires {len(tfire)} (of them in this line's no-rule cell {sum(1 for i in tfire if i in offm)}), both {len(both)}, engine only {len(only_e)}, tape only {len(only_t)}")
            for i in only_e:
                t = tall.get(i)
                P(f"  engine only: {i} no-rule {offm[i]['kind'] if i in offm else 'not in the no-rule cell'} {pc(offm[i]) if i in offm else 0:+.2f} | tape row: {('state, SELL ' + str(t.get('SELL')) + ', class ' + t['cl']) if t else 'not in the state'}")
            for i in only_t:
                r = next((x for x in fc[(line, "2p5_1", "sk")] if f"{x['sym']}-{x['sig']}" == i), None)
                P(f"  tape only: {i} class {tfire[i]['cl']} | engine rule cell: {(r['kind'] + f' {pc(r):+.2f} held ' + str((r['ext'] - r['ent']) // 1000) + ' s') if r else 'no such trade'}")
        P("")
    # ---- 7
    P("## 7. Count on the engine's own rows (seen data; slots not re-run): the rule exit is kept only when the short stands X bps or more against us at the exit fill, else the no-rule outcome of the same setup")
    P("")
    P("Δ pp a month against the same cell without the rule, K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026 | 16 months K0N · K5N | exits kept K0N: n = no-rule stop · small · win; Σ % no-rule → rule")
    P("")
    for key in LAB:
        P(f"### {LAB[key]} (rule, no re-entry)")
        P("| exit only when | Δ pp a month | 16 mo | kept K0N | no-rule Σ % stop · small · win → rule Σ % | opposite side (exit only when LESS than X against): Δ pp a month · 16 mo |")
        P("|---|---|---|---|---|---|")
        prep = {}
        for line in LINES:
            fl = sb_fills(root, LINES[line][key] + "_sk")
            offm = {key4(r): r for r in fc[(line, key, "off")]}
            rows = []
            for r in fc[(line, key, "sk")]:
                if r["kind"] == "sb" and key4(r) in offm and key4(r) in fl:
                    o = offm[key4(r)]
                    rows.append(dict(adv=(fl[key4(r)][0] / r["ent_px"] - 1) * 1e4, d=pc(r) - pc(o), per=per_of(r), ocl="stop" if o["kind"] == "stop" else "win" if o["pnl"] > 0 else "small", o=pc(o), r=pc(r)))
            prep[line] = rows
        for x in (-1e9, 10, 20, 30, 50, 75, 100, 150, 200, 300):
            a, b, s16, o16 = [], [], [], []
            for line in LINES:
                for per in ("2025", "2026"):
                    a.append(sum(q["d"] for q in prep[line] if q["adv"] >= x and q["per"] == per) / MONTHS[per])
                    b.append(sum(q["d"] for q in prep[line] if q["adv"] < x and q["per"] == per) / MONTHS[per])
                s16.append(sum(q["d"] for q in prep[line] if q["adv"] >= x) / 16)
                o16.append(sum(q["d"] for q in prep[line] if q["adv"] < x) / 16)
            kk = [q for q in prep["K0N"] if q["adv"] >= x]
            c = collections.Counter(q["ocl"] for q in kk)
            so = collections.Counter()
            for q in kk:
                so[q["ocl"]] += q["o"]
            f4 = lambda v: " · ".join(f"{z:+.2f}" for z in v)  # noqa: E731
            P(f"| {'always (the run)' if x < -1e8 else f'>= {x} bps against'} | {f4(a)} | {f4(s16)} | {len(kk)} = {c['stop']} · {c['small']} · {c['win']} | {so['stop']:+.1f} · {so['small']:+.1f} · {so['win']:+.1f} → {sum(q['r'] for q in kk):+.1f} | {f4(b)} · {f4(o16)} |")
        P("")

    # ---- 8
    P("## 8. Cells against the 2,5 % base over the 16 months (day-block 90 % interval of the delta), and a MODEL on the engine's rows: the wide stop on the first entry, the rule, one re-entry — the re-entry trade taken from the 2,5 % cell (its own 2,5 % stop); first-come recomputed. Seen data, not an engine run")
    P("")

    def refc(rows):
        rows = sorted(rows, key=lambda r: (r["ent"], r["sym"]))
        busy, out = -1, []
        for r in rows:
            if r["ent"] >= busy:
                busy = r["ext"]
                out.append(r)
        return out

    hyb = {}
    for line in LINES:
        for wide, tight in (("10_1", "2p5_1"), ("10_2", "2p5_2")):
            for rk in ("sk1", "sk2"):
                ga, gb = collections.defaultdict(list), collections.defaultdict(list)
                for r in allr[(line, wide, rk)]:
                    ga[(r["w"], r["sym"], r["level"])].append(r)
                for r in allr[(line, tight, rk)]:
                    gb[(r["w"], r["sym"], r["level"])].append(r)
                rows, rep, miss = [], 0, 0
                for k, v in ga.items():
                    v = sorted(v, key=lambda x: x["ent"])
                    rows.append(v[0])
                    if len(v) > 1:
                        b = sorted(gb.get(k, []), key=lambda x: x["ent"])
                        if len(b) > 1 and b[1]["ent"] == v[1]["ent"]:
                            rows.append(b[1])
                            rep += 1
                        else:
                            rows.append(v[1])
                            miss += 1
                hyb[(line, wide, rk)] = (refc(rows), rep, miss)
    P("| cell | pp a month K0N 2025 · 2026 · K5N 2025 · 2026 | Δ vs 2,5 % base | 16 mo Δ vs base K0N [90 %] · K5N [90 %] | Δ vs the same stop / take without the rule |")
    P("|---|---|---|---|---|")
    sel = [((k, r), None) for k, r in (("10_1", "off"), ("10_2", "off"), ("10_1", "sk"), ("10_2", "sk"), ("10_1", "sk1"), ("10_2", "sk1"), ("2p5_2", "off"), ("2p5_2", "sk1"), ("2p5_1", "sk1"))]
    sel += [((k, r), "h") for k in ("10_1", "10_2") for r in ("sk1", "sk2")]
    for (key, rk), h in sel:
        a, c, e, o = [], [], [], []
        for line in LINES:
            rows = hyb[(line, key, rk)][0] if h else fc[(line, key, rk)]
            base = fc[(line, "2p5_1", "off")]
            for per in ("2025", "2026"):
                v = sum(pc(r) for r in rows if per_of(r) == per) / MONTHS[per]
                a.append(v)
                c.append(v - pp((line, "2p5_1", "off"), per))
                o.append(v - pp((line, key, "off"), per))
            d = daily(rows, "2025-08-01", LAST_DAY) - daily(base, "2025-08-01", LAST_DAY)
            lo, hi = boot(d, 16.0)
            e.append(f"{d.sum() / 16:+.2f} [{lo:+.2f}; {hi:+.2f}]")
        f4 = lambda v: " · ".join(f"{x:+.2f}" for x in v)  # noqa: E731
        nm = f"MODEL {LAB[key]} · {rk}, re-entry with the 2,5 % stop (swapped {hyb[('K0N', key, rk)][1]} / kept {hyb[('K0N', key, rk)][2]} K0N)" if h else f"{LAB[key]} · {rk}"
        P(f"| {nm} | {f4(a)} | {f4(c)} | {' · '.join(e)} | {f4(o)} |")
    P("")
    P("Shape of the model cells and of their neighbours, 16 months (columns as section 2)")
    P("")
    P("| cell | line | mean | sd | Sharpe m | m>=3 | m<0 | worst m | stops (max/mo) | <=-1 % (max/mo) | <-2,5 % | worst trade | re-high d | max dd | st / min row | WR | R:R | Sharpe d | trades |")
    P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    for line in LINES:
        for key in ("10_1", "10_2"):
            for rk in ("sk1", "sk2"):
                s_ = shape(hyb[(line, key, rk)][0], ALLMO)
                P(f"| MODEL {LAB[key]} · {rk} | {line} | {s_['mean']:+.2f} | {s_['sd']:.2f} | {s_['sh']:.2f} | {s_['m3']} | {s_['neg']} | {s_['worst']:+.2f} | {s_['stops']} ({s_['stmax']}) | {s_['big']} ({s_['bigmax']}) | {s_['t25']} | {s_['wt']:+.2f} | {s_['rehigh']} | {s_['dd']:.2f} | {s_['srow']} / {s_['mrow']} | {s_['wr']:.0f} | {s_['rrr']:.2f} | {s_['dsh']:.2f} | {s_['n']} |")
    P("")
    P("Months of the model cell «10 % + base take · sk1, re-entry with the 2,5 % stop»: net % (stops · small · wins), K0N | K5N")
    P("")
    ma, mb = month_series(hyb[("K0N", "10_1", "sk1")][0]), month_series(hyb[("K5N", "10_1", "sk1")][0])
    for m in ALLMO:
        P(f"{m} | {ma[m]['net']:+.2f} ({ma[m]['st']} · {ma[m]['sm']} · {ma[m]['w']}) | {mb[m]['net']:+.2f} ({mb[m]['st']} · {mb[m]['sm']} · {mb[m]['w']})")
    P("")
    # ---- 9
    P("## 9. The two lines share their trades; the re-entries of the rule cells")
    P("")
    i0 = {(r["sym"], r["sig"]) for r in fc[("K0N", "2p5_1", "off")]}
    i5 = {(r["sym"], r["sig"]) for r in fc[("K5N", "2p5_1", "off")]}
    P(f"no-rule base: K0N {len(i0)} trades, K5N {len(i5)}, in both {len(i0 & i5)} ({100 * len(i0 & i5) / len(i5):.0f} % of K5N)")
    for line in LINES:
        for key in LAB:
            g = collections.defaultdict(list)
            for r in fc[(line, key, "sk1")]:
                g[(r["w"], r["sym"], r["level"])].append(r)
            first = {k: min(v, key=lambda x: x["ent"]) for k, v in g.items()}
            re_ = [r for k, v in g.items() for r in v if r is not first[k] and first[k]["kind"] == "sb"]
            c = collections.Counter("stop" if r["kind"] == "stop" else "win" if r["pnl"] > 0 else "small" for r in re_)
            sm = collections.Counter()
            for r in re_:
                sm["stop" if r["kind"] == "stop" else "win" if r["pnl"] > 0 else "small"] += pc(r)
            y = collections.Counter()
            for r in re_:
                y[per_of(r)] += pc(r)
            P(f"{line} · {LAB[key]} · sk1: re-entry trades (first-come) {len(re_)} = stops {c['stop']} · {sm['stop']:+.1f} %, small minuses {c['small']} · {sm['small']:+.1f} %, wins {c['win']} · {sm['win']:+.1f} %; net {sum(sm.values()):+.1f} % (2025 {y['2025']:+.1f} · 2026 {y['2026']:+.1f})")
    P("")

    # ---- 10
    P("## 10. The executor's «without the 5 best setups» and its mirror: Δ pp a month against the same cell without the rule, without the 5 setups (window, coin, level) with the largest GAIN of the rule | without the 5 with the largest LOSS; K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026")
    P("")
    P("| cell | Δ | without the 5 largest gains | without the 5 largest losses |")
    P("|---|---|---|---|")
    for key in LAB:
        for rk in VER:
            d0, g5, l5 = [], [], []
            for line in LINES:
                for per in ("2025", "2026"):
                    gain = collections.Counter()
                    for r in fc[(line, key, rk)]:
                        if per_of(r) == per:
                            gain[(r["w"], r["sym"], r["level"])] += pc(r)
                    for r in fc[(line, key, "off")]:
                        if per_of(r) == per:
                            gain[(r["w"], r["sym"], r["level"])] -= pc(r)
                    v = sorted(gain.values())
                    d = sum(v) / MONTHS[per]
                    d0.append(d)
                    g5.append(d - sum(v[-5:]) / MONTHS[per])
                    l5.append(d - sum(v[:5]) / MONTHS[per])
            f4 = lambda v: " · ".join(f"{x:+.2f}" for x in v)  # noqa: E731
            P(f"| {LAB[key]} · {rk} | {f4(d0)} | {f4(g5)} | {f4(l5)} |")
    P("")
    open(outp, "w", encoding="utf-8").write("\n".join(L) + "\n")
    print("\n".join(L[:12]))


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], sys.argv[3] if len(sys.argv) > 3 else None)
