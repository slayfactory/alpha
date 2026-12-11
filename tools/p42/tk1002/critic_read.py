#!/usr/bin/env python3
"""TK-1002 critic read (srv, read only, no engine run): the chatter clause recounted and the readings the executor did not count.

  systemd-run --unit=tk1002c-read --wait --collect -p MemoryMax=8G -p CPUQuota=100% -p Nice=15 /data/tk592/venv/bin/python -I /data/tk1002c/critic_read.py /data/tk1002/tape /data/tk1002/out/model.json > critic-read.txt

Sections: [recount] the 30 cells from the executor's rows by my own sums (three money lines, pp a month against (a), the shape of the months, whole period and old period apart);
[list] the trades the widest clause (e) newly fires on, one by one, with the depth and length of the move our way, the coin's own noise, the re-entry;
[ladder] hold lengths and depths other than 5 / 15 s and 10 bps, depth in units of the coin's noise;
[reentry] the same newly fired trades with ONE re-entry at the entry line (ride to the original exit; the re-entry with its own 2,5 % stop);
[touch] the level-touch and busy conditions switched off; [roll] the rule re-armed after the 60th second (close at or over the entry held H s);
[strict] the opposite direction — the exit needs the adverse state to HOLD (fewer exits), priced by the no-rule twin rows; [river] RIVERUSDT 10.12; the hot-hour flag.
Tape model = the executor's (`model.py` `decide` / `reprice`, TK-996 `stall_count.reentry`, TK-991 `counts.cap`); % of the deposit, position = deposit, first-come rows. Everything here is seen data, post hoc."""
from __future__ import annotations

import collections
import datetime as dt
import json
import sys

import numpy as np

sys.path.insert(0, "/data/tk1002/code")
import model as MD  # noqa: E402

R, K, Cn, C, S = MD.R, MD.K, MD.Cn, MD.C, MD.S
N, COST = 60, 1.0
MON = {"P25": 5.0, "P26o": 11.0, "NEW": 27.0 / 30.44}
D0, D1 = dt.date(2025, 8, 1), dt.date(2026, 12, 10)
OLD_END = dt.date(2026, 11, 13)
SH = {"S1": "2,5 % stop + re-entry", "S2": "10 % stop", "S3": "10 % stop + far take"}
TWIN = {"S1": "x_e25_cn", "S2": "cn_s10p0_m1", "S3": "cn_s10p0_m2"}
INF = 1e9


def pc(r): return r["pnl"] / 25.0


def per(r): return "P25" if r["mo"] < "2026" else ("P26o" if r["day"] <= "2026-11-13" else "NEW")


def ecl(r): return "stop" if r["kind"] == "stop" else ("win" if r["pnl"] > 0 else "small")


def longest(flags) -> int:
    best = cur = 0
    for f in flags:
        cur = cur + 1 if f else 0
        best = max(best, cur)
    return best


def shape(rows: list, last: dt.date = D1) -> dict:
    """key lines of a cell from its first-come rows (my own code): day = the exit day (UTC)."""
    rr = [r for r in rows if r["fc"] and dt.datetime.fromtimestamp(r["ext"] / 1000, dt.timezone.utc).date() <= last]
    n = (last - D0).days + 1
    d = np.zeros(n)
    for r in rr:
        d[min(max((dt.datetime.fromtimestamp(r["ext"] / 1000, dt.timezone.utc).date() - D0).days, 0), n - 1)] += pc(r)
    cum = np.cumsum(d)
    top, since, wait, dd = 0.0, -1, 0, 0.0
    for i, c in enumerate(cum):
        if c > top + 1e-12:
            wait, top, since = max(wait, i - since), c, i
        dd = max(dd, top - c)
    wait = max(wait, n - 1 - since)
    mo = collections.defaultdict(float)
    for r in rr:
        mo[r["mo"]] += pc(r)
    o = sorted(rr, key=lambda r: r["ext"])
    st = [r for r in rr if r["kind"] == "stop"]
    sm = [r for r in rr if r["kind"] != "stop" and r["pnl"] <= 0]
    wi = [r for r in rr if r["kind"] != "stop" and r["pnl"] > 0]
    wm = min(mo, key=lambda m: mo[m])
    return dict(tot=float(cum[-1]), st=(len(st), sum(map(pc, st))), sm=(len(sm), sum(map(pc, sm))), wi=(len(wi), sum(map(pc, wi))), wait=wait, dd=dd, worst=mo[wm], worst_m=wm, neg=sum(1 for v in mo.values() if v < 0),
                m3=sum(1 for v in mo.values() if v >= 3), sh=float(d.mean() / d.std(ddof=1) * np.sqrt(365)), srow=longest(r["kind"] == "stop" for r in o), mrow=longest(r["pnl"] <= 0 for r in o),
                wr=100.0 * len(wi) / max(1, len(rr)), worst_tr=min(map(pc, rr)), lt1=sum(1 for r in rr if pc(r) <= -1.0), mo=dict(mo))


def shape_line(tag: str, m: dict) -> str:
    return (f"{tag:<34} Σ {m['tot']:+7.2f} | stops {m['st'][0]:>2} · {m['st'][1]:+7.2f} | small {m['sm'][0]:>3} · {m['sm'][1]:+7.2f} | wins {m['wi'][0]:>3} · {m['wi'][1]:+7.2f} | wait {m['wait']:>3} d | dd {m['dd']:5.2f} | worst month {m['worst']:+6.2f} ({m['worst_m']}) | "
            f"m<0 {m['neg']} | m>=3 {m['m3']:>2} | Sharpe {m['sh']:.2f} | stops row {m['srow']} | minus row {m['mrow']:>2} | WR {m['wr']:.0f} | worst trade {m['worst_tr']:+.2f} | trades <= -1 %: {m['lt1']}")


def recount(M: dict, P) -> None:
    P("## [recount] the executor's rows, my sums. pp a month against (a): 2025 · 2026 (to 10.12) | 2026 old · new days | whole period Σ Δ %")
    neg25 = neg26o = pos26 = tot = 0
    for sh in SH:
        for ln in ("K0N", "K5N"):
            a = [r for r in M["cells"][f"{sh}/{ln}/a"] if r["fc"]]
            sa = {p: sum(pc(r) for r in a if per(r) == p) for p in MON}
            for v in ("b", "c", "e", "f"):
                x = [r for r in M["cells"][f"{sh}/{ln}/{v}"] if r["fc"]]
                sx = {p: sum(pc(r) for r in x if per(r) == p) for p in MON}
                d = {p: sx[p] - sa[p] for p in MON}
                d26 = (d["P26o"] + d["NEW"]) / (MON["P26o"] + MON["NEW"])
                tot += 1
                neg25 += d["P25"] < 0
                neg26o += d["P26o"] < 0
                pos26 += d26 > 0
                P(f"{sh} {ln} ({v}): {d['P25'] / 5:+.2f} · {d26:+.2f} | {d['P26o'] / 11:+.2f} · {d['NEW'] / MON['NEW']:+.2f} | {sum(d.values()):+.2f}   (Σ % by period: {d['P25']:+.2f} / {d['P26o']:+.2f} / {d['NEW']:+.2f})")
    P(f"cells other than (a): {tot}; 2025 negative in {neg25}; 2026 to 13.11 negative in {neg26o}; 2026 whole (with the new days) positive in {pos26}")
    P("")
    P("## [recount] the shape of the months: whole period 01.08.2025-10.12.2026, then the old period alone (to 13.11.2026, before RIVERUSDT)")
    for last, nm in ((D1, "whole period"), (OLD_END, "old period to 13.11.2026")):
        for sh in SH:
            for ln in ("K0N", "K5N"):
                P(f"### {nm} — {SH[sh]} — {ln}")
                P(shape_line("base 2,5 % stop", shape(M["base"][ln], last)))
                for v in ("a", "b", "e", "f"):
                    P(shape_line(f"({v})", shape(M["cells"][f"{sh}/{ln}/{v}"], last)))
    P("")
    P("## [recount] months, 10 % stop, K0N: base | (a) | (b) | (b) − (a)")
    ba, a, b = (shape(x)["mo"] for x in (M["base"]["K0N"], M["cells"]["S2/K0N/a"], M["cells"]["S2/K0N/b"]))
    for m in sorted(a):
        P(f"{m} | {ba.get(m, 0):+6.2f} | {a[m]:+6.2f} | {b.get(m, 0):+6.2f} | {b.get(m, 0) - a[m]:+6.2f}")
    worse = sum(1 for m in a if b.get(m, 0) - a[m] < -1e-9)
    better = sum(1 for m in a if b.get(m, 0) - a[m] > 1e-9)
    P(f"(b) against (a): better in {better} months, worse in {worse}, equal in {len(a) - better - worse}")
    P("")
    P("## [recount] trades that take a slot freed by an earlier exit (first-come), 10 % stop K0N: in the variant's first-come rows and not in (a)'s")
    fa = {(r["id"], r["ent"]) for r in M["cells"]["S2/K0N/a"] if r["fc"]}
    for v in ("b", "e", "f"):
        ex = [r for r in M["cells"][f"S2/K0N/{v}"] if r["fc"] and (r["id"], r["ent"]) not in fa]
        fv = {(r["id"], r["ent"]) for r in M["cells"][f"S2/K0N/{v}"] if r["fc"]}
        lost = [r for r in M["cells"]["S2/K0N/a"] if r["fc"] and (r["id"], r["ent"]) not in fv]
        P(f"({v}): gained " + ("; ".join(f"{r['day']} {r['sym']} {r['kind']} {pc(r):+.2f}" for r in ex) or "none") + " | lost " + ("; ".join(f"{r['day']} {r['sym']} {pc(r):+.2f}" for r in lost) or "none"))


def exit_at(t, ctxs, b1: int) -> dict | None:
    """market exit at the end of bar b1 (the executor's `reprice`), plus ONE re-entry at the entry line for every stop shape and the same re-entry with its own 2,5 % stop."""
    cp = Cn.cap(t, ctxs, b1)
    if cp is None:
        return None
    ctx = ctxs.get(t)
    t_ms = int((t.b0 + b1 + 1) * 1000)
    f = sum(C.remaining(L, t_ms) for k, L in ctx.lots.items() if k >= 0 and L["ent_ms"] < t_ms) / S.TOT
    ent, px1 = t.ent_px / 1e8, cp["px"]
    base = t.pnl / 25.0
    no = cp["cf"] / 25.0 - base - 0.01 * COST * f
    out = dict(f=f, base=base, no=no, ms=cp["ms"], adv=(px1 - ent) / ent * 1e4, re="none", ride=no, ride25=no, s=int(b1 - t.ke))
    r1 = S.reentry(t, b1)
    if r1 is not None and r1[0] == "dead":
        out["re"] = "dead"
    elif r1 is not None and r1[0] >= t.xe:
        out["re"] = "after"
    elif r1 is not None:
        k, f1 = r1
        out["re"], out["re_s"] = "ride", int(k - b1)
        out["ride"] = 0.01 * f * ((f1 - px1) / ent * 1e4 - S.FEE_RT - 2 * COST)
        hit = np.flatnonzero(t.px["hi"][k:t.xe + 1] >= f1 * 1.025)
        out["ride25"] = no + 0.01 * f * (-250.0 - S.FEE_RT - 2 * COST) if len(hit) else out["ride"]
        out["re_stop25"] = bool(len(hit))
    return out


def roll_bar(t, hold: int, cap_s: int | None):
    """first bar b >= ke+60 whose close and the hold-1 closes before it are all at or over the entry, the level untouched from the entry to b; before the original exit."""
    last, lo, ent = t.px["last"], t.px["lo"], t.ent_px / 1e8
    s, e = t.ke + 1, min(t.xe, len(last))
    if cap_s is not None:
        e = min(e, t.ke + cap_s + 1)
    if e <= s:
        return None
    tch = np.flatnonzero(lo[s:e] <= t.L)
    e2 = s + int(tch[0]) if len(tch) else e
    ok = (last[s:e2] >= ent).astype(np.int64)
    if len(ok) < hold:
        return None
    run = np.convolve(ok, np.ones(hold, np.int64), "valid")
    for i in np.flatnonzero(run == hold):
        b = s + int(i) + hold - 1
        if b >= t.ke + N:
            return b
    return None


def load_cell(shp: str, cell: str, metas: dict, tape: str, setups: dict, ctxs) -> tuple:
    rows = R.load(cell)
    first_ent, recs, skip = {}, [], collections.Counter()
    for r in sorted(rows, key=lambda r: r["ent"]):
        first_ent.setdefault((r["w"], r["sym"], r["level"]), r["ent"])
    for r in rows:
        r["re_row"] = bool(shp == "S1" and first_ent[(r["w"], r["sym"], r["level"])] < r["ent"])
        if r["re_row"] or (r["kind"] != "sb" and r["ext"] - r["ent"] <= 61_000):
            continue
        tm = metas.get(r["id"])
        if tm is None or tm.get("iso") or not tm.get("n"):
            skip["no_tape"] += 1
            continue
        key = (r["root"], r["w"], r["scell"])
        if key not in setups:
            setups[key] = K.read_setups(r["root"], r["w"], r["scell"], R.T.ms_of(R.T.WINDOWS[r["w"]][0] if r["w"] != "fwd" else "2026-11-05"))
        st = setups[key].get((r["sym"], int(r["level"]), int(r["sig"])))
        if st is None or not st["members"] or "L" not in st:
            skip["no_setup"] += 1
            continue
        t = K.Trade(MD.meta_of(r, tm), st, tape)
        d = MD.decide(t, np.load(f"{tape}/{r['id']}.npz")["sv"].astype(float))
        if d is None:
            skip["undecided"] += 1
            continue
        ent, a, b = t.ent_px / 1e8, t.ke + 1, t.ke + N + 1
        c, lo = t.px["last"][a:b], t.px["lo"][a:b]
        ow = (ent - c) / ent * 1e4
        try:
            natr = t.natr() * 1e4
        except Exception:
            natr = float("nan")
        g = dict(r=r, t=t, d=d, depth=float(ow.max()), run=longest(ow > 10.0), adv60=float(-ow[-1]), natr=natr, touch_n=int((lo <= t.L).sum()), close_under=bool((c <= t.L).any()),
                 e_bps=float((ent / t.L - 1) * 1e4), held={h: bool((c[-h:] >= ent).all()) for h in (5, 15, 30, 60)}, x60=None, roll={}, tw={}, mae=0.0)
        if g["run"] != d["run"] or (g["depth"] > 10.0) != d["ever"]:
            skip["flag_mismatch"] += 1
        if r["kind"] != "sb":
            g["x60"] = exit_at(t, ctxs, t.ke + N)
            for h in (5, 15, 30, 60):
                bb = roll_bar(t, h, None)
                if bb is not None:
                    g["roll"][h] = g["x60"] if bb == t.ke + N else exit_at(t, ctxs, bb)
            hi, e = t.px["hi"], min(t.xe, len(t.px["hi"]))
            for pct in (3.0, 4.0, 5.0, 6.0, 7.5):
                w = np.flatnonzero(hi[a:e] >= ent * (1.0 + pct / 100.0))
                if len(w):
                    g["tw"][pct] = exit_at(t, ctxs, a + int(w[0]))
            g["mae"] = float((hi[a:e].max() / ent - 1.0) * 100.0) if e > a else 0.0
        recs.append(g)
    return rows, recs, skip


def summ(name: str, fired: list, mode: str = "no") -> str:
    """fired = [(rec, x)]: newly fired trades with their exit dict; classes by the engine row."""
    fired = [(g, x) for g, x in fired if g["r"]["fc"]]
    by = {c: [0, 0.0] for c in ("stop", "small", "win")}
    sp = {p: [0, 0.0] for p in MON}
    for g, x in fired:
        v = x[mode]
        by[ecl(g["r"])][0] += 1
        by[ecl(g["r"])][1] += v
        sp[per(g["r"])][0] += 1
        sp[per(g["r"])][1] += v
    tot = sum(x[mode] for _, x in fired)
    best = max(fired, key=lambda z: z[1][mode]) if fired else None
    bs = f"best {best[0]['r']['sym']} {best[1][mode]:+.2f} → without it {tot - best[1][mode]:+.2f}" if best else "-"
    pos = sum(1 for _, x in fired if x[mode] > 1e-9)
    return (f"{name:<46} n {len(fired):>3} (Δ > 0: {pos:>2}) | stops {by['stop'][0]:>2} · {by['stop'][1]:+6.2f} | small {by['small'][0]:>3} · {by['small'][1]:+6.2f} | wins {by['win'][0]:>3} · {by['win'][1]:+6.2f} | Σ {tot:+6.2f} | "
            f"pp/mo 2025 {sp['P25'][1] / 5:+.2f} · 2026 old {sp['P26o'][1] / 11:+.2f} · new days Σ {sp['NEW'][1]:+.2f} ({sp['NEW'][0]}) | {bs}")


def fire60(g: dict, hold: int = 1, depth: float = 10.0, natr_k: float | None = None, touch: str = "on", busy: bool = True, close_ge: float = 0.0) -> bool:
    """the 60-s decision with the clause «our way» = a run of `hold` closes deeper than `depth` bps (or deeper than natr_k x the coin's noise); touch: on / close (a wick does not count) / off."""
    d = g["d"]
    if busy and not d["busy"]:
        return False
    if touch == "on" and not d["untouched"]:
        return False
    if touch == "close" and g["close_under"]:
        return False
    if g["adv60"] < close_ge:
        return False
    if natr_k is not None:
        return bool(g["depth"] <= natr_k * g["natr"])
    if depth >= INF:
        return True
    if hold > 1:
        return g["run"] < hold if depth == 10.0 else False
    return g["depth"] <= depth


def variant_rows(rows: list, fired: list, mode: str) -> list:
    fx = {g["r"]["id"]: x for g, x in fired}
    out = []
    for r in rows:
        x = fx.get(r["id"]) if not r.get("re_row") else None
        if x is None:
            out.append(dict(r))
            continue
        out.append(dict(r, kind="sb", pnl=(x["base"] + x["no"]) * 25.0, ext=x["ms"]))
        if mode != "no" and x["re"] == "ride":
            out.append(dict(r, pnl=(x[mode] - x["no"]) * 25.0, ent=x["ms"], kind="stop" if (r["kind"] == "stop" or (mode == "ride25" and x.get("re_stop25"))) else r["kind"]))
    return R.first_come(out)


def main(tape: str, mjson: str) -> None:
    out = []

    def P(s=""):
        out.append(s)
        print(s, flush=True)

    M = json.load(open(mjson))
    recount(M, P)
    metas = {m["id"]: m for m in (json.loads(ln) for ln in open(f"{tape}/meta.jsonl", encoding="utf-8"))}
    ctxs, setups = Cn.Ctxs(tape), {}
    for shp, ln in (("S2", "K0N"), ("S2", "K5N"), ("S3", "K0N"), ("S1", "K0N")):
        cell = R.SHAPES[shp][0 if ln == "K0N" else 1]
        rows, recs, skip = load_cell(shp, cell, metas, tape, setups, ctxs)
        P("")
        P(f"# ===== {SH[shp]} — {ln} ({cell}): rows {len(rows)}, decided at the 61st second {len(recs)} (engine exits {sum(1 for g in recs if g['r']['kind'] == 'sb')}), skipped {dict(skip)}")
        alive = [g for g in recs if g["r"]["kind"] != "sb" and g["x60"] is not None]
        new = lambda **kw: [(g, g["x60"]) for g in alive if fire60(g, **kw)]  # noqa: E731
        e_set = new(depth=INF)
        if (shp, ln) in (("S2", "K0N"), ("S1", "K0N")):
            P("## [list] trades the widest clause (e) newly fires on: day coin | engine row | depth bps our way · longest run s · coin noise bps (1-min range) · depth / noise | at 60 s bps against | Δ exit | re-entry | Δ with re-entry | Δ re-entry with its own 2,5 % stop")
            for g, x in sorted(e_set, key=lambda z: z[0]["r"]["ent"]):
                r = g["r"]
                P(f"{r['day']} {r['sym']:<15} {r['kind']:<5} {pc(r):+6.2f} fc {r['fc']} | {g['depth']:6.1f} · {g['run']:>2} · {g['natr']:6.1f} · {g['depth'] / g['natr']:5.2f} | {g['adv60']:+7.1f} | {x['no']:+6.2f} | {x['re']:<5} {x.get('re_s', ''):>5} | {x['ride']:+6.2f} | {x['ride25']:+6.2f}")
        P("## [ladder] decision at 60 s, level untouched, busy, close at or over the entry; the clause «our way» varied. Newly fired against (a), no re-entry")
        for h in (2, 3, 4, 5, 8, 10, 15, 30):
            P(summ(f"run of >= {h} s deeper than 10 bps", new(hold=h)))
        for dp in (12.5, 15.0, 20.0, 30.0, 50.0, INF):
            P(summ(f"a close deeper than {dp:g} bps" if dp < INF else "no clause (e)", new(depth=dp)))
        for k in (0.25, 0.5, 1.0, 2.0):
            und = [(g, g["x60"]) for g in alive if fire60(g, natr_k=k) and not fire60(g)]
            P(summ(f"a close deeper than {k:g} x coin noise: adds", und))
            lost = [g for g in recs if g["r"]["kind"] == "sb" and not (g["depth"] <= k * g["natr"])]
            P(f"{'':<46} … and would no longer fire on {len(lost)} of the engine's exits (not priced here)")
        P(summ("(f) close within 10 bps under the entry", new(depth=INF, close_ge=-10.0)))
        P("## [reentry] the same newly fired trades with ONE re-entry at the entry line (ride to the original exit) / the re-entry with its own 2,5 % stop")
        for nm, kw in (("(b) run >= 5 s", dict(hold=5)), ("(e) no clause", dict(depth=INF))):
            f = new(**kw)
            st = collections.Counter(x["re"] for g, x in f if g["r"]["fc"])
            P(summ(nm + " · no re-entry", f, "no"))
            P(summ(nm + " · one re-entry", f, "ride") + f" | re-entry states {dict(st)}")
            P(summ(nm + " · re-entry, own 2,5 % stop", f, "ride25") + f" | re-entries stopped at 2,5 %: {sum(1 for g, x in f if g['r']['fc'] and x.get('re_stop25'))}")
        P("## [touch] the other switch-off conditions (no re-entry). Newly fired against (a)")
        P(summ("(a) clause, level touch ignored", new(touch="off")))
        P(summ("(a) clause, only a CLOSE at the level counts", new(touch="close")))
        P(summ("no clause, level touch ignored", new(depth=INF, touch="off")))
        P(summ("no clause, only a CLOSE at the level counts", new(depth=INF, touch="close")))
        P(summ("(a) clause, quiet coins too (busy off)", new(busy=False)))
        P(summ("no clause, quiet coins too", new(depth=INF, busy=False)))
        P(summ("no clause, touch ignored, quiet too", new(depth=INF, busy=False, touch="off")))
        left = [g for g in alive if not fire60(g, depth=INF)]
        why = collections.Counter(("not busy" if not g["d"]["busy"] else "level touched" if not g["d"]["untouched"] else "under the entry at 60 s") for g in left if g["r"]["fc"])
        P(f"left alone by the widest clause (e): {sum(why.values())} trades {dict(why)}; of them stops {sum(1 for g in left if g['r']['fc'] and g['r']['kind'] == 'stop')}, Σ {sum(pc(g['r']) for g in left if g['r']['fc']):+.2f} %, worst {min((pc(g['r']) for g in left if g['r']['fc']), default=0):+.2f}")
        P("## [roll] the rule re-armed (the exit itself with a debounce): from the 60th second on, exit at the first second whose close and the H − 1 closes before it are all at or over the entry, level untouched since the entry, coin busy (flag of the first 60 s); the engine's exits (a) stay. Newly fired against (a)")
        rolls = {}
        for h in (5, 15, 30, 60):
            f = [(g, g["roll"][h]) for g in recs if g["roll"].get(h) is not None and g["d"]["busy"]]
            rolls[h] = f
            ss = [x["s"] for g, x in f if g["r"]["fc"]]
            P(summ(f"H = {h} s", f) + f" | fired at the 60th second {sum(1 for v in ss if v == N)}, later {sum(1 for v in ss if v > N)} (median second {int(np.median([v for v in ss if v > N] or [0]))})")
            P(summ(f"H = {h} s, one re-entry", f, "ride"))
        if ln == "K0N":
            P("### the trades of H = 15 s: day coin | engine row | second of the exit | Δ exit | Δ with re-entry")
            for g, x in sorted(rolls[15], key=lambda z: z[0]["r"]["ent"]):
                if g["r"]["fc"]:
                    P(f"{g['r']['day']} {g['r']['sym']:<15} {g['r']['kind']:<5} {pc(g['r']):+6.2f} | {x['s']:>4} | {x['no']:+6.2f} | {x['ride']:+6.2f}")
        P("## [twin] the same insurance by price alone: rule (a) as now and a hard stop tighter than 10 % (model: market exit at the end of the second whose high is X % over the entry; trades open at the 61st second only)")
        P(f"trades (a) leaves alone by the worst move against us: >= 2,5 %: {sum(1 for g in alive if g['r']['fc'] and g['mae'] >= 2.5)} · >= 3 %: {sum(1 for g in alive if g['r']['fc'] and g['mae'] >= 3)} · >= 5 %: {sum(1 for g in alive if g['r']['fc'] and g['mae'] >= 5)}; "
          + "; ".join(f"{g['r']['day']} {g['r']['sym']} worst {g['mae']:.1f} % → ended {pc(g['r']):+.2f}" for g in sorted(alive, key=lambda g: -g["mae"]) if g["r"]["fc"] and g["mae"] >= 2.5))
        tws = {}
        for pct in (3.0, 4.0, 5.0, 6.0, 7.5):
            tws[pct] = [(g, g["tw"][pct]) for g in alive if g["tw"].get(pct) is not None]
            P(summ(f"hard stop {pct:g} % instead of 10 %", tws[pct]))
        if shp in ("S2", "S3"):
            P("## [strict] the opposite direction: the engine's exits (a) that would NOT happen if the adverse state had to hold; priced by the no-rule twin rows of the old windows (to 24.11). Δ = twin − rule row, by the class of the twin row")
            tw = {f"{r['sym']}-{r['sig']}": r for r in R.T.load_cell(R.ROOT_OLD, TWIN[shp] if ln == "K0N" else TWIN[shp].replace("cn_", "k5_"), R.OLD_W) if r["day"] <= "2026-11-24"}
            sb = [g for g in recs if g["r"]["kind"] == "sb" and g["r"]["fc"] and g["r"]["id"] in tw]
            P(f"engine exits with a twin row: {len(sb)} of {sum(1 for g in recs if g['r']['kind'] == 'sb' and g['r']['fc'])}")

            def strict(nm, keep):
                kk = [g for g in sb if keep(g)]
                by = {c: [0, 0.0] for c in ("stop", "small", "win")}
                sp = {p: 0.0 for p in MON}
                for g in kk:
                    w = tw[g["r"]["id"]]
                    dlt = pc(w) - pc(g["r"])
                    by[ecl(w)][0] += 1
                    by[ecl(w)][1] += dlt
                    sp[per(g["r"])] += dlt
                tail = [pc(tw[g["r"]["id"]]) for g in kk if pc(tw[g["r"]["id"]]) < -2.5]
                P(f"{nm:<58} exits undone {len(kk):>3} | twin stops {by['stop'][0]:>2} · {by['stop'][1]:+6.2f} | small {by['small'][0]:>3} · {by['small'][1]:+6.2f} | wins {by['win'][0]:>3} · {by['win'][1]:+6.2f} | Σ {sum(v[1] for v in by.values()):+6.2f} | "
                  f"pp/mo 2025 {sp['P25'] / 5:+.2f} · 2026 old {sp['P26o'] / 11:+.2f} | trades worse than −2,5 % let back: {len(tail)} · {sum(tail):+.2f}")
            strict("all exits undone (the price of rule (a) itself)", lambda g: True)
            for h in (5, 15, 30, 60):
                strict(f"exit only if the last {h} closes are all at or over the entry", lambda g, h=h: not g["held"][h])
            for xb in (2.5, 5.0, 7.5, 10.0, 12.5, 15.0, 20.0, 40.0):
                strict(f"exit only if >= {xb:g} bps against us at 60 s", lambda g, xb=xb: g["adv60"] < xb)
            for k in (0.1, 0.25, 0.5, 1.0):
                strict(f"exit only if >= {k:g} x coin noise against us at 60 s", lambda g, k=k: g["adv60"] < k * g["natr"])
            P("### the engine's exits standing under 20 bps over the entry at the 60th second: day coin | bps against at 60 s | coin noise bps | rule row % | twin row (kind, %) | Δ if not exited")
            for g in sorted((g for g in sb if g["adv60"] < 20.0), key=lambda g: g["adv60"]):
                w = tw[g["r"]["id"]]
                P(f"{g['r']['day']} {g['r']['sym']:<15} | {g['adv60']:5.1f} | {g['natr']:6.1f} | {pc(g['r']):+6.2f} | {w['kind']:<5} {pc(w):+6.2f} | {pc(w) - pc(g['r']):+6.2f}")
            P("### the tail trades the rule exits (twin row worse than −2,5 %): " + "; ".join(f"{g['r']['day']} {g['r']['sym']} at 60 s {g['adv60']:+.1f} bps, twin {pc(tw[g['r']['id']]):+.2f}" for g in sorted(sb, key=lambda g: g["adv60"]) if pc(tw[g["r"]["id"]]) < -2.5))
        if shp in ("S2", "S3"):
            P("## [shape] rebuilt rows, first-come recomputed: the key lines of the variants not in the executor's report")
            P(shape_line("(a) rebuilt", shape(variant_rows(rows, [], "no"))))
            for nm, kw, mode in (("(b) no re-entry", dict(hold=5), "no"), ("(b) one re-entry", dict(hold=5), "ride"), ("(b) re-entry, own 2,5 % stop", dict(hold=5), "ride25"), ("(e) one re-entry", dict(depth=INF), "ride"),
                                 ("(e) re-entry, own 2,5 % stop", dict(depth=INF), "ride25")):
                P(shape_line(nm, shape(variant_rows(rows, new(**kw), mode))))
                P(shape_line(nm + " · old period", shape(variant_rows(rows, new(**kw), mode), OLD_END)))
            for h in (15, 30):
                P(shape_line(f"re-armed H = {h} s", shape(variant_rows(rows, rolls[h], "no"))))
                P(shape_line(f"re-armed H = {h} s · old period", shape(variant_rows(rows, rolls[h], "no"), OLD_END)))
                P(shape_line(f"re-armed H = {h} s, one re-entry", shape(variant_rows(rows, rolls[h], "ride"))))
            ma, mb, mr = (shape(variant_rows(rows, f, m))["mo"] for f, m in (([], "no"), (new(hold=5), "no"), (new(hold=5), "ride")))
            P("### months: (a) | (b) | (b) + one re-entry | (b) + re-entry − (a)")
            for m in sorted(ma):
                P(f"{m} | {ma[m]:+6.2f} | {mb.get(m, 0):+6.2f} | {mr.get(m, 0):+6.2f} | {mr.get(m, 0) - ma[m]:+6.2f}")
            P(f"(b) + re-entry against (a): better in {sum(1 for m in ma if mr.get(m, 0) - ma[m] > 1e-9)} months, worse in {sum(1 for m in ma if mr.get(m, 0) - ma[m] < -1e-9)}")
            for pct in (4.0, 5.0):
                P(shape_line(f"(a) + hard stop {pct:g} %", shape(variant_rows(rows, tws[pct], "no"))))
                P(shape_line(f"(a) + hard stop {pct:g} % · old period", shape(variant_rows(rows, tws[pct], "no"), OLD_END)))
        for g in recs:
            if g["r"]["sym"] == "RIVERUSDT" and g["r"]["day"] == "2026-12-10":
                x = g["x60"]
                P(f"## [river] {g['r']['id']} {g['r']['kind']} {pc(g['r']):+.2f} | depth {g['depth']:.1f} bps · run {g['run']} s · coin noise {g['natr']:.1f} bps · at 60 s {g['adv60']:+.1f} bps against · entry {g['e_bps']:.1f} bps over the level · touch {g['touch_n']} · "
                  f"busy {g['d']['busy']} | exit at 60 s Δ {x['no']:+.2f} (share open {x['f']:.2f}) | re-entry {x['re']} {x.get('re_s', '')} s · Δ {x['ride']:+.2f} · own 2,5 % stop {x.get('re_stop25')} Δ {x['ride25']:+.2f} | re-armed {[(k, round(v['no'], 2), v['s']) for k, v in g['roll'].items() if v]} | worst move against {g['mae']:.1f} % | tighter stop {[(k, round(v['no'], 2), v['s']) for k, v in g['tw'].items() if v]}")
                n60, nc24 = R.hot_counts("RIVERUSDT", int(g["r"]["sig"]))
                P(f"## [river] hot-hour flag of the signal: prints in the 60 min before {n60}, in the 24 h before {nc24}, threshold 1,25 x mean hour = {1.25 * nc24 / 24:.0f} → flag {'1 (hot: NOT in the calm-hours line)' if n60 >= 1.25 * nc24 / 24 else '0 (in the calm-hours line)'}; margin {n60 / (1.25 * nc24 / 24):.2f}")


if __name__ == "__main__":
    main(*sys.argv[1:3])
