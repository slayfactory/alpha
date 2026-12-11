#!/usr/bin/env python3
"""TK-999 step 0 (before any engine work): the rule «S60 + busy flag» on the STORED rows — the 9 tail trades of the 10 % stop, the 8 base stops it misses, and the money of the rule on top of
the 10 % stop + far take on the tape model. Stored cells + stored 1-s tape only, NO engine run, NO book.

  TK991_TICKFIX=/data/tk991/entry_sec.json /data/tk943/venv/bin/python tail_check.py /data/tk985/p3/run /data/tk991/tape75 <out.json>      (srv; /data/tk991/code + /data/tk985/code-s1b-a3 on the path;
  unit: systemd-run --unit tk999-tail --collect -p MemoryMax=8G ...)

Rule (TK-996 critic, claim 3 / line 5): state at 60 s = open at tau = the END of the 1-s bar holding fill + 60 s (b0 + ke + 61) x 1000 ms, every 1-s close of bars ke + 1 .. ke + 60 >= entry x (1 - 10 bps)
(never 10 bps our way), every 1-s low > L (level untouched), the close of bar ke + 60 >= entry (the price is not under our fill); busy flag = the taker-sell notional of bars ke + 1 .. ke + 60 > 0 and >= the
median of the rolling 60-s sums of the 30 min before the entry bar (`critic_count.activity`, SELL). Exit = market close of every lot open at tau (`ev_cf.counterfactual` E8, fill = the first trade after the
boundary), + 1 bp a market leg. Re-entry (`stall_count.reentry`): none / ONE at the engine's entry line E (a fresh approach from above, level unstabbed, within 60 min, fill at E) and then the original
trade rides to its own exit / ONE + the state rule once more (state only, no flow flag) N s after the re-entry. The helper code below is copied from `tools/p42/tk996/{states,critic_count}.py` and
`tools/p42/tk994/stall_count.py`; the ONE change: «open» and «the re-entry is before the exit» are judged by the exit of the CELL's own stored trade (the 10 % cell lives hours longer than the 2,5 % base), the lots and
fills come from the cell's own order log (`ev_twin.load_ctx` on the cell's row).
Money = % of the deposit (engine net x 5 on 2 500 $ / 25), position = deposit; pp a month = Σ / months, months 5 (Aug-Dec 2025) / 11 (Jan 1 - Nov 13 2026) as TK-998. Slot effects (a freed slot taking a later
setup) are NOT modelled. Found on seen data: a description that sizes the check, not a verdict.
"""
from __future__ import annotations

import collections
import json
import sys

import numpy as np

for p in ("/data/tk991/code", "/data/tk985/code-s1b-a3"):
    sys.path.insert(0, p)
import counts as Cn  # noqa: E402,F401
import ev_cf as C  # noqa: E402
import ev_tape as T  # noqa: E402
import ev_twin as W  # noqa: E402
import lib as K  # noqa: E402

MONTHS = {"2025": 5.0, "2026": 11.0}
LAST_DAY = "2026-11-13"
FEE_RT = 2 * K.FEE_TAKER
TOT = 5e8
COST = 1.0
N = 60
CLS = ("stop", "small", "win")
LINES = {"K0N": dict(base="x_e25_cn", wide="cn_s10p0_m2"), "K5N": dict(base="k5n_e25", wide="k5_s10p0_m2")}
ORDER = (("K0N", "2025"), ("K0N", "2026"), ("K5N", "2025"), ("K5N", "2026"))
VARS = ("no", "ride", "sec")
VLAB = {"no": "no re-entry", "ride": "one re-entry", "sec": "re-entry + the rule once more"}


# ───────────────────────────── helpers copied from tk996 / tk994 ─────────────────────────────

def sell_flag(t) -> tuple[bool, float, float]:
    """critic_count.activity(t, 60)['SELL']: the taker-sell notional of bars ke+1..ke+60 >= the median of the rolling 60-s sums over the 30 min before the entry bar."""
    z = np.load(f"{t._tape_dir}/{t.id}.npz")
    ke, a0 = t.ke, max(0, t.ke - 1800)
    v = z["sv"].astype(float)
    c = np.concatenate([[0.0], np.cumsum(v[a0:ke])])
    roll = c[N:] - c[:-N]
    x = float(v[ke + 1:ke + N + 1].sum())
    med = float(np.median(roll)) if len(roll) else 0.0
    return bool(len(roll) and x > 0 and x >= med), x, med


def reentry(t, j: int, horizon: int = 3600):
    """stall_count.reentry: the engine's own entry line E again (a fresh approach from above), within `horizon`; fill at E (a gap below E: the first price of the bar); dead if that first price <= L."""
    lo, last, first = t.px["lo"], t.px["last"], t.px["first"]
    end = min(len(lo), j + 1 + horizon)
    if end <= j + 1:
        return None
    cross = np.flatnonzero((lo[j + 1:end] <= t.E) & (last[j:end - 1] > t.E))
    if len(cross) == 0:
        return None
    k = j + 1 + int(cross[0])
    if first[k] <= t.L:
        return ("dead", None)
    return k, (t.E if first[k] > t.E else float(first[k]))


def clauses(t, r) -> dict:
    """the state clauses of `states.in_state(t, 60)` one by one (True = the clause holds) judged with the exit of the CELL's row `r`."""
    ke, ent, px = t.ke, t.ent_px / 1e8, t.px
    out = dict(tape=ke + N < len(px["last"]))
    if not out["tape"]:
        return out
    tau = (t.b0 + ke + N + 1) * 1000
    a, b = ke + 1, ke + N + 1
    out["open"] = bool(r["ext"] > tau)
    out["ours"] = not bool((px["last"][a:b] < ent * 0.999).any())        # never 10 bps our way (1-s closes)
    out["level"] = not bool((px["lo"][a:b] <= t.L).any())                # level untouched
    out["profit"] = bool(px["last"][ke + N] >= ent)                      # the price is not under our fill at 60 s
    out["state"] = all(out[k] for k in ("open", "ours", "level", "profit"))
    out["busy"], out["sv_x"], out["sv_med"] = sell_flag(t)
    out["fire"] = out["state"] and out["busy"]
    out["adv_bps"] = (px["last"][ke + N] - ent) / ent * 1e4              # + = against the short
    out["min_bps"] = (px["last"][a:b].min() - ent) / ent * 1e4
    return out


def first_fail(c: dict) -> str:
    if not c["tape"]:
        return "no tape"
    for k, lab in (("open", "closed before 60 s"), ("ours", "went 10 bps our way"), ("level", "level touched"), ("profit", "in profit at 60 s")):
        if not c[k]:
            return lab
    return "quiet coin (busy flag false)" if not c["busy"] else "-"


def all_fails(c: dict) -> str:
    if not c["tape"]:
        return "no tape"
    f = [lab for k, lab in (("open", "closed<60s"), ("ours", "10bps-our-way"), ("level", "level-touched"), ("profit", "profit@60s"), ("busy", "quiet")) if not c[k]]
    return ", ".join(f) if f else "-"


def cell_ctx(t, r):
    m = dict(t.m)
    for k in ("ent", "ext", "kind", "pnl", "gross", "fees", "fund", "cl", "orders", "ent_px", "level_e8", "day", "mo"):
        m[k] = r[k]
    return W.load_ctx(m, t._tape_dir, None)


def rule_money(t, r, c: dict) -> dict | None:
    """Δ of the rule on the cell's trade r in % of the deposit: no / ride / sec re-entry (state_exit of critic_count with the CELL's pnl, exit and lots)."""
    b1 = t.ke + N
    t_ms = int((t.b0 + b1 + 1) * 1000)
    if t_ms > r["ext"]:
        return None
    ctx = cell_ctx(t, r)
    cf = C.counterfactual(ctx, "E8", t_ms)
    if not cf["changed"]:
        return None
    ms, px_, cut = C.exec_at(ctx, t_ms)
    f = sum(C.remaining(L, t_ms) for k, L in ctx.lots.items() if k >= 0 and L["ent_ms"] < t_ms) / TOT
    ent, px1 = t.ent_px / 1e8, px_ / 1e8
    pnl_cell = r["pnl"] / 25.0
    pnl_exit = cf["cf_pnl"] / 25.0 - 0.01 * COST * f
    no = pnl_exit - pnl_cell
    d = dict(f=f, px1=px1, exit_pct=(px1 / ent - 1) * 100, pnl_exit=pnl_exit, no=no, ride=no, sec=no, st="none", cut=bool(cut), lots=len([k for k in ctx.lots if k >= 0 and ctx.lots[k]["ent_ms"] < t_ms]))
    r1 = reentry(t, b1)
    xe = int(r["ext"] // 1000 - t.b0)
    if r1 is not None and r1[0] == "dead":
        d["st"] = "dead"
    elif r1 is not None:
        k, f1 = r1
        if k >= xe:
            d["st"] = "after"
        else:
            g = 0.01 * f * ((f1 - px1) / ent * 1e4 - FEE_RT - 2 * COST)
            d["ride"] = d["sec"] = g
            d["st"], d["f1"] = "ride", f1
            px = t.px
            a, b = k + 1, k + N + 1
            tau2 = int((t.b0 + k + N + 1) * 1000)
            if k + N < len(px["last"]) and tau2 < r["ext"] and not (px["last"][a:b] < f1 * 0.999).any() and not (px["lo"][a:b] <= t.L).any() and px["last"][k + N] >= f1:
                _ms, px2, _cut = C.exec_at(ctx, tau2)
                d["sec"] = no + 0.01 * f * ((f1 - px2 / 1e8) / ent * 1e4 - FEE_RT - 2 * COST)
                d["st"] = "second"
    return d


# ───────────────────────────── outcome lines ─────────────────────────────

def outcome(r: dict, ev: dict | None, var: str) -> dict:
    """the cell's trade after the rule variant: pnl, class (an exit at 60 s = win / small by sign; a trade that rides after a re-entry keeps its class)."""
    pnl = r["pnl"] / 25.0
    if var == "off" or ev is None:
        return dict(pnl=pnl, cl=r["cl"], fired=False, mo=r["mo"])
    d = ev["money"]
    new = pnl + d[var]
    riding = (var == "ride" and d["st"] in ("ride", "second")) or (var == "sec" and d["st"] == "ride")
    cl = r["cl"] if riding else ("win" if new > 0 else "small")
    return dict(pnl=new, cl=cl, fired=True, mo=r["mo"])


def lines(outs: list, per: str) -> str:
    s = {c: (sum(1 for o in outs if o["cl"] == c), sum(o["pnl"] for o in outs if o["cl"] == c)) for c in CLS}
    tail = [o for o in outs if o["pnl"] < -2.5]
    tot = sum(o["pnl"] for o in outs)
    return (f"stops {s['stop'][0]:3d} · {s['stop'][1]:+7.2f} | small {s['small'][0]:3d} · {s['small'][1]:+7.2f} | wins {s['win'][0]:3d} · {s['win'][1]:+7.2f} | "
            f"tail(<-2.5) {len(tail):2d} · {sum(o['pnl'] for o in tail):+7.2f} | Σ {tot:+7.2f} | pp/mo {tot / MONTHS[per]:+.2f}")


def months_row(outs: list) -> str:
    by = collections.defaultdict(float)
    for o in outs:
        by[o["mo"]] += o["pnl"]
    return " ".join(f"{m[2:]}:{v:+.1f}" for m, v in sorted(by.items()))


def main(root: str, tape: str, outp: str):
    trades: dict = {}
    for t in K.load_trades(root, tape):
        trades.setdefault(t.id, t)
    print(f"tape trades {len(trades)}; months {MONTHS}; rule S60 + busy (SELL), 1 bp a market leg; slot effects NOT modelled\n")
    rows = {}
    for ln, cs in LINES.items():
        for nm in ("base", "wide"):
            rows[(ln, nm)] = [r for r in T.load_cell(root, cs[nm]) if r["day"] <= LAST_DAY and r["fc"]]
    # ---------------- gate G1: stored rows and tape agree on the entry; the base cell reproduces the TK-998 plus
    mism = collections.Counter()
    for (ln, nm), rs in rows.items():
        for r in rs:
            t = trades.get(f"{r['sym']}-{r['sig']}")
            if t is None:
                mism[(ln, nm, "no tape")] += 1
            elif abs(t.ent - r["ent"]) > 1 or abs(t.ent_px - r["ent_px"]) > 1:
                mism[(ln, nm, "entry differs")] += 1
    print("G1 rows without tape / with another entry:", dict(mism) or "none")
    pp = {}
    for (ln, per) in ORDER:
        for nm in ("base", "wide"):
            sel = [r for r in rows[(ln, nm)] if (r["mo"] < "2026") == (per == "2025")]
            pp[(ln, per, nm)] = sum(r["pnl"] / 25.0 for r in sel) / MONTHS[per]
    print("G1 stored pp a month  base:", " / ".join(f"{pp[(l, p, 'base')]:+.2f}" for l, p in ORDER), "| 10 % + far take:", " / ".join(f"{pp[(l, p, 'wide')]:+.2f}" for l, p in ORDER),
          "| plus:", " / ".join(f"{pp[(l, p, 'wide')] - pp[(l, p, 'base')]:+.2f}" for l, p in ORDER), "(TK-998: +2,30 / +1,46 / +1,36 / +1,49)\n")

    # ---------------- evaluate the rule on every row of the four cell sets
    ev: dict = {}
    for key, rs in rows.items():
        for r in rs:
            t = trades.get(f"{r['sym']}-{r['sig']}")
            if t is None:
                continue
            c = clauses(t, r)
            e = dict(c=c, money=None)
            if c.get("fire"):
                e["money"] = rule_money(t, r, c)
            ev[(key, r["sym"], r["sig"])] = e

    def fired(key, r):
        e = ev.get((key, r["sym"], r["sig"]))
        return e if e and e["money"] is not None else None

    # ---------------- part A: the 42 base stops (tape trades, the base cell's own exit)
    print("== A. the base stops (tape trades of TK-991, class `stop` of the 2,5 % base cell): caught / missed by S60 + busy")
    allt = list(trades.values())
    stops = [t for t in allt if t.cl == "stop"]
    caught, missed = [], []
    for t in stops:
        rr = dict(ext=t.ext, ent=t.ent, ent_px=t.ent_px)
        c = clauses(t, rr)
        (caught if c.get("fire") else missed).append((t, c))
    print(f"base stops {len(stops)}: caught {len(caught)}, missed {len(missed)}")
    tails = {}
    for ln in LINES:
        for r in rows[(ln, "wide")]:
            if r["pnl"] / 25.0 < -2.5:
                tails.setdefault((r["sym"], r["sig"]), (ln, r))
    tail_ids = {f"{s}-{g}" for s, g in tails}
    for t, c in missed:
        print(f"  missed {t.sym:12s} {t.m['day']} base pnl {t.pnl / 25.0:+.2f} % open {(t.ext - t.ent) / 1000:7.0f} s | state fails: {all_fails(c)} | tail trade of the 10 % cell: {'YES' if t.id in tail_ids else 'no'}")
    print(f"missed stops that are among the tail trades: {sum(1 for t, _ in missed if t.id in tail_ids)} of {len(missed)}; caught stops that are tail trades: {sum(1 for t, _ in caught if t.id in tail_ids)}\n")

    # ---------------- part B: the tail trades of the 10 % + far take cell
    print(f"== B. the {len(tails)} tail trades of 10 % + far take (pnl < -2,5 % of the deposit, first-come rows of cn_s10p0_m2 / k5_s10p0_m2, unique by coin + signal)")
    nfire = 0
    for (sym, sig), (ln, r) in sorted(tails.items(), key=lambda x: x[1][1]["ent"]):
        t = trades.get(f"{sym}-{sig}")
        e = ev.get(((ln, "wide"), sym, sig))
        if t is None or e is None:
            print(f"  {sym} {r['day']}: no tape")
            continue
        c = e["c"]
        base_cl = f"base {t.cl} {t.pnl / 25.0:+.2f} % open {(t.ext - t.ent) / 1000:.0f} s"
        mm = e["money"]
        if c["fire"] and mm is not None:
            nfire += 1
            ex = (f"FIRES: exit {mm['exit_pct']:+.2f} % of the entry price at 60 s (adverse {c['adv_bps']:+.0f} bps), trade pnl {r['pnl'] / 25.0:+.2f} % -> {mm['pnl_exit']:+.2f} % (saves {mm['no']:+.2f}); "
                  f"re-entry: {mm['st']}, one re-entry {mm['ride']:+.2f} / rule once more {mm['sec']:+.2f} (Δ vs the trade's own result)")
        elif c["fire"]:
            ex = "fires but the exit is not before the cell's exit / nothing changes"
        else:
            ex = f"no fire: {first_fail(c)} [all: {all_fails(c)}]; adverse at 60 s {c.get('adv_bps', float('nan')):+.0f} bps, best close {c.get('min_bps', float('nan')):+.0f} bps"
        print(f"  {sym:11s} {r['day']} line {ln} | cell pnl {r['pnl'] / 25.0:+.2f} % open {(r['ext'] - r['ent']) / 3.6e6:.1f} h | {base_cl} | sell flag x/med {c.get('sv_x', 0):.0f}/{c.get('sv_med', 0):.0f} | {ex}")
    print(f"tail trades the rule fires on at 60 s: {nfire} of {len(tails)}\n")

    # ---------------- part C: money
    print("== C. money on the tape model, cell rows as stored (first-come), per line and period: three lines + tail; Δ vs the same cell without the rule | vs the 2,5 % base")
    for nm, lab in (("base", "2,5 % stop, base take (x_e25_cn / k5n_e25) + rule [reproduction of TK-996 line 5: −0,22 / −0,07 / +0,02 pp over K0N + K5N union, see gate G2]"), ("wide", "10 % stop + far take (cn_s10p0_m2 / k5_s10p0_m2) + rule")):
        print(f"\n--- {lab}")
        res = {}
        for (ln, per) in ORDER:
            sel = [r for r in rows[(ln, nm)] if (r["mo"] < "2026") == (per == "2025")]
            nofire = [outcome(r, None, "off") for r in sel]
            print(f"  {ln} {per}: n {len(sel)} | no rule      | {lines(nofire, per)}")
            fires = [(r, fired((ln, nm), r)) for r in sel]
            fl = [(r, e) for r, e in fires if e]
            print(f"      rule fires {len(fl)} = wins {sum(1 for r, _ in fl if r['cl'] == 'win')} · small {sum(1 for r, _ in fl if r['cl'] == 'small')} · stops {sum(1 for r, _ in fl if r['cl'] == 'stop')}; re-entry states {dict(collections.Counter(e['money']['st'] for _, e in fl))}")
            for v in VARS:
                outs = [outcome(r, e, v) for r, e in fires]
                base_pp = pp[(ln, per, "base")]
                tot = sum(o["pnl"] for o in outs) / MONTHS[per]
                res[(ln, per, v)] = (tot, tot - pp[(ln, per, nm)], tot - base_pp)
                print(f"      {VLAB[v]:30s} | {lines(outs, per)} | vs same cell {tot - pp[(ln, per, nm)]:+.2f} | vs 2,5 % base {tot - base_pp:+.2f}")
                d_cl = {c: (sum(1 for r, e in fl if r["cl"] == c), sum(e["money"][v] for r, e in fl if r["cl"] == c)) for c in CLS}
                print(f"        Δ by the class of the fired trade (stops · small · wins, n · Σ %): {d_cl['stop'][0]} · {d_cl['stop'][1]:+.2f} | {d_cl['small'][0]} · {d_cl['small'][1]:+.2f} | {d_cl['win'][0]} · {d_cl['win'][1]:+.2f}")
                print(f"        by month: {months_row(outs)}")
        print(f"  SUMMARY pp a month in the order K0N 2025 / K0N 2026 / K5N 2025 / K5N 2026 — {'rule on the 2,5 % base' if nm == 'base' else 'rule on 10 % + far take'}:")
        for v in VARS:
            print(f"    {VLAB[v]:30s} level {' / '.join(f'{res[(l, p, v)][0]:+.2f}' for l, p in ORDER)} | vs same cell without the rule {' / '.join(f'{res[(l, p, v)][1]:+.2f}' for l, p in ORDER)} | vs the 2,5 % base {' / '.join(f'{res[(l, p, v)][2]:+.2f}' for l, p in ORDER)}")

    # ---------------- gate G2: per-trade Δ of the base rows against the critic's own state_exit (Cn.cap on the base ctx)
    print("\n== G2. the base cell: my per-trade Δ (cell ctx) against the critic's (`Cn.cap` on the tape trade); max |difference| in % of the deposit")
    ctxs = Cn.Ctxs(tape)
    mx, n2 = 0.0, 0
    for ln in LINES:
        for r in rows[(ln, "base")]:
            e = fired((ln, "base"), r)
            if not e:
                continue
            t = trades[f"{r['sym']}-{r['sig']}"]
            cp = Cn.cap(t, ctxs, t.ke + N)
            if cp is None:
                continue
            no = cp["cf"] / 25.0 - t.pnl / 25.0 - 0.01 * COST * e["money"]["f"]
            mx = max(mx, abs(no - e["money"]["no"]))
            n2 += 1
    print(f"G2 compared {n2} fired base rows, max |Δ no re-entry| {mx:.2e}")
    json.dump({f"{k[0][0]}|{k[0][1]}|{k[1]}|{k[2]}": dict(c={a: (bool(b) if isinstance(b, (bool, np.bool_)) else float(b)) for a, b in v["c"].items()}, money=v["money"]) for k, v in ev.items()}, open(outp, "w"), default=str)


if __name__ == "__main__":
    main(*sys.argv[1:4])
