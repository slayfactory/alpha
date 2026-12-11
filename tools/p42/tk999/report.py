#!/usr/bin/env python3
"""TK-999: reads the engine batch of the stuck-busy exit (48 cells x 16 windows: 8 off + 24 rule + 16 description cells) by the pre-registered output (`kb/task/TK-999/prereg.md`).

  python3 report.py <run root, the directory holding <window>/<cell>/> <out.json> <out.txt> [--dry]      (srv; /data/tk985/code-s1b-a3 on the path for ev_tape.load_cell)
  --dry: every rule cell is read as its own `off` cell (checks the code on the stored batch /data/tk985/p3/run, no rule exits).

Rows: ev_tape.load_cell (money = engine net x 5 on 2 500 $; % of the deposit = pnl / 25; position = deposit, first-come flag `fc` as TK-983 / part3). Periods: 2025 = Aug-Dec (5 months), 2026 = Jan 1 - 13 Nov (11 months)
as the TK-998 grid (trades entered after 13.11.2026 are cut, `LAST_DAY`), so the deltas sit beside the ledger of VESSELS § 5; the all-windows numbers (as `part3.md`) are printed beside the base. pp a month = sum / months of the period.
Classes: stop = engine kind `stop`; rule exit = kind `RULE_KIND` (a win if pnl > 0 else a small minus, printed also as its own line); small minus = the rest with pnl <= 0; win = pnl > 0.
Delta noise: day-block bootstrap (resample the calendar days of the period with replacement, 4 000 draws, seed 999) of the daily difference of two cells, 90 % interval in pp a month.
Found on seen data; the verdict rule is the pre-registration's. Read-only.
"""
from __future__ import annotations

import collections
import datetime as dt
import json
import sys

import numpy as np

sys.path.insert(0, "/data/tk985/code-s1b-a3")
import ev_tape as T  # noqa: E402

LAST_DAY = "2026-11-13"
MONTHS = {"2025": 5.0, "2026": 11.0}
PER = ("2025", "2026")
RULE_KIND = "sb"
LINES = {"K0N": dict(zip(("2p5_1", "2p5_2", "10_1", "10_2"), ("x_e25_cn", "cn_s2p5_m2", "cn_s10p0_m1", "cn_s10p0_m2"))),
         "K5N": dict(zip(("2p5_1", "2p5_2", "10_1", "10_2"), ("k5n_e25", "k5_s2p5_m2", "k5_s10p0_m1", "k5_s10p0_m2")))}
RULES = (("off", ""), ("sk", "_sk"), ("sk1", "_sk1"), ("sk2", "_sk2"))        # the verdict cells (the re-entry at the entry line at once)
DESC = (("sk1c", "_sk1c"), ("sk2c", "_sk2c"))                                  # description cells: the re-entry through the engine's later signals after the 5-min cooldown (`srm=1`), NOT in the verdict / best-of
ALLR = RULES + DESC
LABEL = {"2p5_1": "2,5 % + base take", "2p5_2": "2,5 % + far take", "10_1": "10 % + base take", "10_2": "10 % + far take"}
RLAB = {"off": "off", "sk": "rule, no re-entry", "sk1": "rule + one re-entry at the entry line", "sk2": "rule + re-entry at the entry line + rule once more",
        "sk1c": "[desc] rule + one re-entry after the 5-min cooldown", "sk2c": "[desc] rule + re-entry after the cooldown + rule once more"}
TAPE = {"sk": (-0.22, "+0,05 / −0,35 / K5N −0,43"), "sk1": (-0.07, "+0,16 / −0,18 / −0,23"), "sk2": (0.02, "+0,54 / −0,24 / −0,16")}   # critic's tape model, S60 + busy selling, K0N + K5N pooled, base 2,5 % stop
rng_seed = 999
WINDOWS = ("y08", "y09", "y10", "y11", "y12", "m01", "m02", "m03", "m04", "m05", "m06", "wa", "wb", "wc", "n1", "fwd")


def day_of(ms: int) -> str:
    return dt.datetime.fromtimestamp(ms / 1000, dt.timezone.utc).date().isoformat()


def longest(flags) -> int:
    best = cur = 0
    for f in flags:
        cur = cur + 1 if f else 0
        best = max(best, cur)
    return best


def cls(r: dict) -> str:
    return "stop" if r["kind"] == "stop" else "win" if r["pnl"] > 0 else "small"


def metrics(rows: list, per: str) -> dict:
    """three lines + tail + key metrics of the rows (pnl in % of the deposit)."""
    n = len(rows)
    out = dict(n=n)
    for c in ("stop", "small", "win"):
        sel = [x for x in rows if cls(x) == c]
        out[c] = (len(sel), sum(x["pnl"] for x in sel) / 25.0)
    rx = [x for x in rows if x["kind"] == RULE_KIND]
    out["rule"] = (len(rx), sum(x["pnl"] for x in rx) / 25.0)
    tail = [x for x in rows if x["pnl"] / 25.0 < -2.5]
    out["tail"] = (len(tail), sum(x["pnl"] for x in tail) / 25.0)
    tot = sum(x["pnl"] for x in rows) / 25.0
    out["sum"], out["pp"] = tot, tot / MONTHS[per]
    wins = [x["pnl"] for x in rows if x["pnl"] > 0]
    loss = [x["pnl"] for x in rows if x["pnl"] <= 0]
    out["wr"] = 100.0 * len(wins) / n if n else 0.0
    out["rr"] = float(np.mean(wins) / abs(np.mean(loss))) if wins and loss else None
    ordx = sorted(rows, key=lambda x: x["ext"])
    out["max_stops_row"] = longest(cls(x) == "stop" for x in ordx)
    out["max_minus_row"] = longest(x["pnl"] <= 0 for x in ordx)
    days = sorted({x["day"] for x in rows} | {day_of(x["ext"]) for x in rows})
    out["rehigh"], out["sharpe"] = None, None
    if days:
        d0, d1 = dt.date.fromisoformat(days[0]), dt.date.fromisoformat(days[-1])
        span = (d1 - d0).days + 1
        daily = np.zeros(span)
        for x in rows:
            daily[(dt.date.fromisoformat(day_of(x["ext"])) - d0).days] += x["pnl"] / 25.0
        hi, last_hi, gap = 0.0, -1, 0
        for i, v in enumerate(np.cumsum(daily)):
            if v > hi + 1e-12:
                gap, hi, last_hi = max(gap, i - last_hi), v, i
        out["rehigh"] = max(gap, span - 1 - last_hi)
        sd = daily.std(ddof=1) if span > 1 else 0.0
        out["sharpe"] = float(daily.mean() / sd * np.sqrt(365)) if sd > 0 else None
    mo = {}
    for m in sorted({x["mo"] for x in rows}):
        sel = [x for x in rows if x["mo"] == m]
        mo[m] = dict(stop=(sum(1 for x in sel if cls(x) == "stop"), sum(x["pnl"] for x in sel if cls(x) == "stop") / 25.0),
                     small=(sum(1 for x in sel if cls(x) == "small"), sum(x["pnl"] for x in sel if cls(x) == "small") / 25.0),
                     win=(sum(1 for x in sel if cls(x) == "win"), sum(x["pnl"] for x in sel if cls(x) == "win") / 25.0),
                     sum=sum(x["pnl"] for x in sel) / 25.0)
    out["months"] = mo
    out["worst_month"] = min((v["sum"] for v in mo.values()), default=None)
    out["m3"] = (sum(1 for v in mo.values() if v["sum"] >= 3.0), len(mo))
    return out


def daily_sum(rows: list, per: str) -> np.ndarray:
    lo, hi = ("2025-08-01", "2025-12-31") if per == "2025" else ("2026-01-01", LAST_DAY)
    d0, d1 = dt.date.fromisoformat(lo), dt.date.fromisoformat(hi)
    a = np.zeros((d1 - d0).days + 1)
    for x in rows:
        i = (dt.date.fromisoformat(day_of(x["ext"])) - d0).days
        if 0 <= i < len(a):
            a[i] += x["pnl"] / 25.0
    return a


def interval(a: np.ndarray, b: np.ndarray, per: str) -> tuple:
    """90 % day-block interval of the delta (a - b), pp a month."""
    d = a - b
    rng = np.random.default_rng(rng_seed)
    idx = rng.integers(0, len(d), size=(4000, len(d)))
    s = d[idx].sum(axis=1) / MONTHS[per]
    return float(np.percentile(s, 5)), float(np.percentile(s, 95))


def setups(rows: list) -> dict:
    return {(r["w"], r["sym"], r["level"], r["sig"]): r for r in rows}


def main(root: str, outj: str, outt: str, dry: bool) -> None:
    out, L = dict(cells={}, lines={}), []
    P = L.append
    allrows, rows, fcrows = {}, {}, {}
    for line, d in LINES.items():
        for key, off in d.items():
            for rk, suf in ALLR:
                name = off + suf
                src = off if (dry or rk == "off") else name
                allr = [r for r in T.load_cell(root, src) if r["day"] <= LAST_DAY]
                allrows[name] = allr
                rows[name] = [r for r in allr if r["fc"]]
    for line, d in LINES.items():
        for key, off in d.items():
            for rk, suf in ALLR:
                name = off + suf
                for per in PER:
                    sel = [r for r in rows[name] if (r["mo"] < "2026") == (per == "2025")]
                    out["cells"][f"{line}|{key}|{rk}|{per}"] = dict(name=name, **metrics(sel, per))
    C = out["cells"]

    def ppv(line, key, rk, per):
        return C[f"{line}|{key}|{rk}|{per}"]["pp"]

    # ---- owner table
    P("# TK-999 — the stuck-short exit on a busy coin (engine batch; K0N + e / K5N + e; pp a month at position = deposit, 2025 5 months / 2026 11 months to 13.11)")
    P("")
    P("Base 2,5 % + base take (engine fills as-is; TK-989 fill-line correction ≈ −0,7 pp beside every absolute level, deltas unaffected): " +
      " · ".join(f"{ln} {ppv(ln, '2p5_1', 'off', '2025'):+.2f} / {ppv(ln, '2p5_1', 'off', '2026'):+.2f}" for ln in LINES) + "   (part3.md all windows: K0N 3,05 / 3,25, K5N 3,85 / 3,90)")
    P("")
    P("## Owner table — Δ pp a month: against the SAME stop / take without the rule | against the 2,5 % base | day-block 90 % interval of the first; order K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026")
    P("")
    P("| stop + take | rule | Δ vs same off | works vs same off (4 of 4) | Δ vs 2,5 % base | works vs base (4 of 4) | 90 % interval of Δ vs off | tape model (critic) |")
    P("|---|---|---|---|---|---|---|---|")
    ver = {}
    for key in LABEL:
        for rk, _ in RULES[1:]:
            dv, db, iv = [], [], []
            for line in LINES:
                for per in PER:
                    cell = rows[LINES[line][key] + dict(RULES)[rk]]
                    off = rows[LINES[line][key]]
                    base = rows[LINES[line]["2p5_1"]]
                    sel = lambda rr: [r for r in rr if (r["mo"] < "2026") == (per == "2025")]  # noqa: E731
                    dv.append(ppv(line, key, rk, per) - ppv(line, key, "off", per))
                    db.append(ppv(line, key, rk, per) - ppv(line, "2p5_1", "off", per))
                    lo_, hi_ = interval(daily_sum(sel(cell), per), daily_sum(sel(off), per), per)
                    iv.append(f"[{lo_:+.2f}; {hi_:+.2f}]")
            w1, w2 = all(x > 0 for x in dv), all(x > 0 for x in db)
            ver[f"{key}|{rk}"] = (w1, w2, dv, db)
            tp = f"{TAPE[rk][0]:+.2f} ({TAPE[rk][1]})" if key == "2p5_1" else "—"
            P(f"| {LABEL[key]} | {RLAB[rk]} | {' · '.join(f'{x:+.2f}' for x in dv)} | {'**yes**' if w1 else 'no'} | {' · '.join(f'{x:+.2f}' for x in db)} | {'**yes**' if w2 else 'no'} | {' '.join(iv)} | {tp} |")
    out["verdict"] = {k: dict(vs_off=v[0], vs_base=v[1], d_off=v[2], d_base=v[3]) for k, v in ver.items()}
    P("")
    P("Best of 24 new cells (flag): the best Δ vs same off by the sum of the 4 periods: " + max(((sum(v[2]), k) for k, v in ver.items()))[1] + f" ({max(((sum(v[2]), k) for k, v in ver.items()))[0]:+.2f} summed over 4 periods)")
    P("")
    # ---- three lines per cell
    P("## Three lines per cell (stops n · Σ %, small minuses n · Σ %, wins n · Σ %; rule exits n · Σ %; tail = trades worse than −2,5 %), 2025 / 2026 apart")
    P("")
    for line in LINES:
        for key in LABEL:
            P(f"### {line} · {LABEL[key]}")
            P("")
            P("| rule | period | trades | stops | small minuses | wins | rule exits | tail | pp a month | WR % | R:R | перехай d | Sharpe | stops / minuses in a row | worst month % | months ≥ 3 % |")
            P("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
            for rk, _ in ALLR:
                for per in PER:
                    m = C[f"{line}|{key}|{rk}|{per}"]
                    fmt = lambda t: f"{t[0]} · {t[1]:+.1f}"  # noqa: E731
                    rr = f"{m['rr']:.2f}" if m["rr"] else "—"
                    sh = f"{m['sharpe']:.2f}" if m["sharpe"] is not None else "—"
                    P(f"| {RLAB[rk]} | {per} | {m['n']} | {fmt(m['stop'])} | {fmt(m['small'])} | {fmt(m['win'])} | {fmt(m['rule'])} | {fmt(m['tail'])} | {m['pp']:+.2f} | {m['wr']:.1f} | {rr} | {m['rehigh']} | {sh} | {m['max_stops_row']} / {m['max_minus_row']} | {m['worst_month']:+.2f} | {m['m3'][0]} of {m['m3'][1]} |")
            P("")
    # ---- rule exits: what they hit, stop enrichment
    P("## Rule exits against the same setup without the rule (matched by window, coin, level, signal; first-come rows of the rule cell)")
    P("")
    P("| line · stop + take · rule | rule exits | of them: stop / small / win in the off cell | stops cut % of off stops | trades cut % of all | unmatched trades in the rule cell (re-entries, refilled slots) | the same trades in the off cell, Σ % (stops · small · wins) | the same trades at the rule exit, Σ % (of the off stops · small · wins · all) |")
    P("|---|---|---|---|---|---|---|---|")
    for line in LINES:
        for key in LABEL:
            off = setups(rows[LINES[line][key]])
            for rk, suf in ALLR[1:]:
                cell = rows[LINES[line][key] + suf]
                rx = [r for r in cell if r["kind"] == RULE_KIND]
                k0 = collections.Counter()
                k0s = collections.Counter()
                for r in rx:
                    o = off.get((r["w"], r["sym"], r["level"], r["sig"]))
                    k0[cls(o) if o else "none"] += 1
                    if o:
                        k0s[cls(o)] += o["pnl"] / 25.0
                        k0s["rule"] += r["pnl"] / 25.0
                        k0s["r_" + cls(o)] += r["pnl"] / 25.0
                nst = sum(1 for r in off.values() if r["kind"] == "stop")
                um = sum(1 for r in cell if (r["w"], r["sym"], r["level"], r["sig"]) not in off)
                P(f"| {line} · {LABEL[key]} · {RLAB[rk]} | {len(rx)} | {k0['stop']} / {k0['small']} / {k0['win']} / unmatched {k0['none']} | {100 * k0['stop'] / nst if nst else 0:.0f} | {100 * len(rx) / max(1, len(cell)):.0f} | {um} | {k0s['stop']:+.1f} · {k0s['small']:+.1f} · {k0s['win']:+.1f} | {k0s['r_stop']:+.1f} · {k0s['r_small']:+.1f} · {k0s['r_win']:+.1f} · {k0s['rule']:+.1f} |")
                out["cells"][f"{line}|{key}|{rk}|rx"] = dict(n=len(rx), off_cls=dict(k0), off_sum={c: k0s[c] for c in ("stop", "small", "win")}, rule_sum=k0s["rule"], rule_by_off={c: k0s["r_" + c] for c in ("stop", "small", "win")})
    P("")
    # ---- a plus without the 5 setups it rests on
    P("## Δ pp a month against the same off cell without the 5 setups with the largest gain (a setup = window, coin, level; the rule cell's trades of it, re-entries included, minus the off cell's); order K0N 2025 · K0N 2026 · K5N 2025 · K5N 2026")
    P("")
    P("| stop + take | rule | Δ as in the owner table | Δ without the 5 best setups | the 5 best setups' gain, pp a month |")
    P("|---|---|---|---|---|")
    for key in LABEL:
        for rk, _ in RULES[1:]:
            a, g5 = [], []
            for line in LINES:
                for per in PER:
                    inper = lambda rr: [r for r in rr if (r["mo"] < "2026") == (per == "2025")]  # noqa: E731
                    gain = collections.Counter()
                    for r in inper(rows[LINES[line][key] + dict(RULES)[rk]]):
                        gain[(r["w"], r["sym"], r["level"])] += r["pnl"] / 25.0
                    for r in inper(rows[LINES[line][key]]):
                        gain[(r["w"], r["sym"], r["level"])] -= r["pnl"] / 25.0
                    top = sum(sorted(gain.values(), reverse=True)[:5]) / MONTHS[per]
                    d = ppv(line, key, rk, per) - ppv(line, key, "off", per)
                    a.append(d - top)
                    g5.append(top)
            P(f"| {LABEL[key]} | {RLAB[rk]} | {' · '.join(f'{x:+.2f}' for x in out['verdict'][f'{key}|{rk}']['d_off'])} | {' · '.join(f'{x:+.2f}' for x in a)} | {' · '.join(f'{x:+.2f}' for x in g5)} |")
            out["verdict"][f"{key}|{rk}"]["d_off_wo_top5"] = a
    P("")
    # ---- the re-entries of the engine (meta.json of every window: sre_[signals, no approach, rejected, no outcome, entered])
    P("## Re-entries at the entry line (engine counters summed over the 16 windows: signals made · no fresh approach / level reached · rejected by the portfolio · no outcome · entered)")
    P("")
    P("| cell | signals | no approach | rejected | no outcome | entered |")
    P("|---|---|---|---|---|---|")
    for line in LINES:
        for key in LABEL:
            for rk, suf in RULES[2:]:
                name = LINES[line][key] + suf
                tot = [0] * 5
                for w in WINDOWS:
                    try:
                        mj = json.load(open(f"{root}/{w}/{name}/meta.json"))
                        tot = [a + b for a, b in zip(tot, mj.get("short", mj).get("sre_[signals,no_approach,rejected,no_outcome,entered]", [0] * 5))]
                    except (OSError, ValueError):
                        pass
                out["cells"][f"{line}|{key}|{rk}|sre"] = tot
                P(f"| {name} | {' | '.join(str(x) for x in tot)} |")
    P("")
    # ---- months for EVERY cell (stops · small · wins · net; a month at 3 % or more is bold)
    P("## By month, % of the deposit (stops · small minuses · wins · net), every cell; a month with net ≥ 3 % is bold")
    P("")
    for ln in LINES:
        for key in LABEL:
            for rk, _ in ALLR:
                P(f"### {ln} · {LABEL[key]} · {RLAB[rk]}")
                mo = {**C[f"{ln}|{key}|{rk}|2025"]["months"], **C[f"{ln}|{key}|{rk}|2026"]["months"]}
                P("| month | stops | small minuses | wins | net |")
                P("|---|---|---|---|---|")
                for m, v in mo.items():
                    net = f"**{v['sum']:+.2f}**" if v["sum"] >= 3.0 else f"{v['sum']:+.2f}"
                    P(f"| {m} | {v['stop'][0]} · {v['stop'][1]:+.2f} | {v['small'][0]} · {v['small'][1]:+.2f} | {v['win'][0]} · {v['win'][1]:+.2f} | {net} |")
                P("")
    json.dump(out, open(outj, "w"))
    open(outt, "w").write("\n".join(L) + "\n")
    print("\n".join(L[:30]))


if __name__ == "__main__":
    a = [x for x in sys.argv[1:] if x != "--dry"]
    main(a[0], a[1], a[2], "--dry" in sys.argv)
