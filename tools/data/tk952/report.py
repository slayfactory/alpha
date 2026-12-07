#!/usr/bin/env python3
"""TK-952 tables (markdown) from out1.jsonl (overlap), out2.jsonl (history), windows.csv (TK-930 windows), ours_health.json.
usage: report.py <dir with the files> <out.md>
Classes (fixed here, before reading part 2): book coin-hour usable = file ok and 0 chain breaks; partly = breaks ≤ 1 % of messages;
broken = file 404 / error or breaks > 1 % of messages. Trades coin-hour (vs Binance Vision ids): usable = missing ≤ 0,1 %;
partly ≤ 2 %; broken > 2 % or file 404. Repeated rows (same id several times) are counted apart — removable by id.
"""
import collections
import json
import os
import sys



def f(x, d=1):
    if x is None:
        return "–"
    if isinstance(x, float):
        return f"{x:,.{d}f}".replace(",", " ").replace(".", ",")
    if isinstance(x, int):
        return f"{x:,}".replace(",", " ")
    return str(x)


def pc(a, b, d=2):
    return "–" if not b else f(100.0 * a / b, d) + " %"


def load(p):
    return [json.loads(x) for x in open(p)] if os.path.exists(p) else []


def book_class(r):
    if r.get("ob") != "ok":
        return "broken"
    m, b = r.get("msgs", 0), r.get("brk", 0)
    if m == 0:
        return "empty"
    if b == 0:
        return "usable"
    return "partly" if b / m <= 0.01 else "broken"


def trade_miss(r):
    t = r.get("trades") or {}
    c = t.get("cells")
    if not c or not t.get("ref_ids"):
        return None
    return (c["ours_only"] + c["neither"]) / t["ref_ids"]


def trade_class(r):
    if r.get("tr") != "ok":
        return "broken"
    t = r.get("trades") or {}
    if t.get("referee") != "vision":
        return "no referee"
    m = trade_miss(r)
    if m is None:
        return "empty"
    return "usable" if m <= 0.001 else ("partly" if m <= 0.02 else "broken")


def part1(rows, md):
    md.append("## Part 1 — overlap with our collector (06.12.2026 full day, 07.12.2026 00–16 UTC)\n")
    md.append("### (a) Best bid / ask: CHFT L2 replay vs our bookTicker at the same exchange update id\n")
    md.append("| coin | day | CHFT msgs compared | equal price+size | equal price | differ | CHFT chain broken | CHFT crossed | ours missed an update | unknown | diff ticks p50 / p99 / max | msgs in our outage (excl.) | best changes ours missed |")
    md.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    T = collections.Counter()
    for r in sorted(rows, key=lambda r: (r["sym"], r["day"])):
        b = r.get("book")
        if not b:
            md.append(f"| {r['sym']} | {r['day'][5:]} | {r.get('error', 'no data')} |" + " |" * 10)
            continue
        t = b["tot"]
        for k, v in t.items():
            T[k] += v
        dt_ = b.get("diff_ticks_max_side")
        md.append(f"| {r['sym']} | {r['day'][5:]} | {f(t['cmp'])} | {pc(t['eq_all'], t['cmp'])} | {pc(t['eq_px'], t['cmp'])} | {f(t['diff'])} | "
                  f"{f(t['diff_chft_unver'])} | {f(t['diff_chft_crossed'])} | {f(t['diff_ours_missed'])} | {f(t['diff_unknown'])} | "
                  f"{'/'.join(f(x, 0) for x in [dt_[0], dt_[2], dt_[3]]) if dt_ else '–'} | {f(t['in_our_outage'])} | "
                  f"{f(t['ours_missed_changes'])} of {f(t['best_changes'])} |")
    md.append(f"| **all** | | {f(T['cmp'])} | {pc(T['eq_all'], T['cmp'], 3)} | {pc(T['eq_px'], T['cmp'], 3)} | {f(T['diff'])} | {f(T['diff_chft_unver'])} | "
              f"{f(T['diff_chft_crossed'])} | {f(T['diff_ours_missed'])} | {f(T['diff_unknown'])} | | {f(T['in_our_outage'])} | "
              f"{f(T['ours_missed_changes'])} of {f(T['best_changes'])} |\n")
    md.append(f"CHFT chain breaks in these hours: {f(T['brk'])}; messages after a break before the next snapshot: {f(T['unver_msgs'])}; "
              f"diff messages older than their snapshot (skipped by rule): {f(T['stale_pre_snap'])}; our bookTicker rows with a repeated update id: {f(T['ours_dup_u'])}.\n")
    md.append("By hour UTC (all coins; our-outage minutes excluded): when does the book differ?\n")
    md.append("| day | hour | coins | compared | differ | of it attributed (ours missed or CHFT chain) | unknown | best changes ours missed |")
    md.append("|---|---|---|---|---|---|---|---|")
    HH = collections.defaultdict(collections.Counter)
    for r in rows:
        for h in (r.get("book") or {}).get("hours", []):
            x = HH[(r["day"], h["h"])]
            x["coins"] += 1
            for k in ("cmp", "diff", "unk", "missed"):
                x[k] += h.get(k, 0)
    for (day, h), x in sorted(HH.items()):
        md.append(f"| {day[5:]} | {h:02d} | {x['coins']} | {f(x['cmp'])} | {f(x['diff'])} ({pc(x['diff'], x['cmp'], 1)}) | {f(x['diff'] - x['unk'])} | {f(x['unk'])} | {f(x['missed'])} |")
    md.append("")
    md.append("### (b) Trades by trade id (referee: Binance Vision `trades` for 06.12; 07.12 — Vision not published yet, referee = the contiguous id range of CHFT ∪ ours)\n")
    md.append("| coin | day | referee ids | CHFT missing | of it only as a zero-price row | of it in our outage | ours missing (stream) | of it in our outage | ours missing after REST backfill | CHFT repeated ids | CHFT zero rows | CHFT price / size ≠ Vision | ours price / size ≠ Vision | CHFT extra | ours extra |")
    md.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    S = collections.Counter()
    for r in sorted(rows, key=lambda r: (r["day"], r["sym"])):
        t = r.get("trades")
        if not t or "cells" not in t:
            continue
        c = t["cells"]
        cm = c["ours_only"] + c["neither"]
        om = c["chft_only"] + c["neither"]
        day = r["day"]
        for k, v in (("ref" + day, t["ref_ids"]), ("cm" + day, cm), ("om" + day, om), ("omo" + day, c["ours_missing_in_outage"]),
                     ("cmo" + day, c["chft_missing_in_our_outage"]), ("ob" + day, c["ours_missing_with_backfill"]), ("dup" + day, t["chft_dup_ids_all_rows"]),
                     ("zero" + day, t["chft_zero_rows"]), ("zo" + day, c.get("chft_zero_only", 0))):
            S[k] += v
        md.append(f"| {r['sym']} | {day[5:]} | {f(t['ref_ids'])} | {f(cm)} ({pc(cm, t['ref_ids'], 3)}) | {f(c.get('chft_zero_only'))} | {f(c['chft_missing_in_our_outage'])} | "
                  f"{f(om)} ({pc(om, t['ref_ids'], 3)}) | {f(c['ours_missing_in_outage'])} | {f(c['ours_missing_with_backfill'])} | {f(t['chft_dup_ids_all_rows'])} | "
                  f"{f(t['chft_zero_rows'])} {json.dumps(t['chft_zero_by_type']) if t['chft_zero_rows'] else ''} | "
                  f"{f(t.get('chft_px_mismatch'))} / {f(t.get('chft_qty_mismatch'))} | {f(t.get('ours_px_mismatch_ids'))} / {f(t.get('ours_qty_mismatch_aggs'))} | "
                  f"{f(t['chft_extra_ids'])} | {f(t['ours_extra_ids'])} |")
    for day in sorted({r["day"] for r in rows}):
        md.append(f"| **all** | {day[5:]} | {f(S['ref' + day])} | {f(S['cm' + day])} ({pc(S['cm' + day], S['ref' + day], 3)}) | {f(S['zo' + day])} | {f(S['cmo' + day])} | "
                  f"{f(S['om' + day])} ({pc(S['om' + day], S['ref' + day], 3)}) | {f(S['omo' + day])} | {f(S['ob' + day])} | {f(S['dup' + day])} | {f(S['zero' + day])} | | | | |")
    md.append("")
    md.append("### (c) Timestamps, ms (p1 / p50 / p99; receive minus exchange event time E; CHFT − ours = the same trade id / update id)\n")
    md.append("| coin | day | CHFT trades recv − E | ours aggTrade rx − E | CHFT depth recv − E | ours bookTicker rx − E | CHFT − ours, same trade id (p10 / p50 / p90) | CHFT − ours, same update id (p10 / p50 / p90) | CHFT trade time = Vision | ours agg time = Vision |")
    md.append("|---|---|---|---|---|---|---|---|---|---|")
    for r in sorted(rows, key=lambda r: (r["sym"], r["day"])):
        t, b = r.get("trades") or {}, r.get("book") or {}
        g = lambda x, ix=(0, 1, 2): "/".join(f(x[i], 0) for i in ix) if x else "–"  # noqa: E731
        md.append(f"| {r['sym']} | {r['day'][5:]} | {g(t.get('chft_recv_minus_E_ms'))} | {g(t.get('ours_rx_minus_E_ms'))} | {g(b.get('chft_depth_recv_minus_E_ms'))} | "
                  f"{g(b.get('ours_bt_rx_minus_E_ms'))} | {g(t.get('chft_recv_minus_ours_rx_ms'), (1, 2, 3))} | {g(b.get('chft_minus_ours_same_u_ms'), (1, 2, 3))} | "
                  f"{pc(t.get('chft_T_eq_vision', 0), t.get('chft_matched'))} | {pc(t.get('ours_T_eq_vision', 0), t.get('ours_T_checked'))} |")
    md.append("")
    md.append("### (d) Gaps — seconds with Vision / referee trades where a side has none of them, and missing-id runs\n")
    md.append("| coin | day | referee seconds | CHFT blind s | ours blind s | CHFT missing runs | ours missing runs | longest CHFT run (ids, s) | longest ours run (ids, s) | CHFT 404 hours |")
    md.append("|---|---|---|---|---|---|---|---|---|---|")
    for r in sorted(rows, key=lambda r: (r["sym"], r["day"])):
        t = r.get("trades")
        if not t or "cells" not in t:
            continue
        lc = max(t["chft_missing_spans"], key=lambda x: x[1], default=None)
        lo = max(t["ours_missing_spans"], key=lambda x: x[1], default=None)
        h404 = [h for h, s in (r.get("chft_trade_missing_hours") or [])] + [h for h, s in ((r.get("book") or {}).get("missing_hours") or [])]
        md.append(f"| {r['sym']} | {r['day'][5:]} | {f(t['ref_seconds'])} | {f(t['chft_blind_seconds'])} | {f(t['ours_blind_seconds'])} | {f(t['chft_missing_n_spans'])} | "
                  f"{f(t['ours_missing_n_spans'])} | {f'{lc[1]}, {(lc[3]-lc[2])/1000:.1f}' if lc else '–'} | {f'{lo[1]}, {(lo[3]-lo[2])/1000:.1f}' if lo else '–'} | "
                  f"{','.join(map(str, sorted(set(h404)))) or '–'} |")
    md.append("")


def part2(rows, md):
    md.append("## Part 2 — CHFT over the whole period, sampled coin-hours (P-42 trade hour + hour before; + random coin-days, seed 952)\n")
    nt = [r for r in rows if not r.get("vision")]
    md.append(f"Coin-hours where Binance Vision has no trades file for the coin-day (coin not trading: not listed yet / delisted) are left out: "
              f"{len(nt)} of {len(rows)} ({sum(1 for r in nt if r.get('ob') == '404')} of them CHFT 404). Below — {len(rows) - len(nt)} coin-hours of trading coins.\n")
    rows = [r for r in rows if r.get("vision")]
    md.append("| month | coin-hours (trade / random) | book 404 | with hour snapshot | hours with chain breaks | breaks ÷ messages | hours silent ≥ 60 s | book usable / partly / broken | trades 404 | trade ids missing vs Vision | repeated trade rows | zero rows / hour | trades usable / partly / broken |")
    md.append("|---|---|---|---|---|---|---|---|---|---|---|---|---|")
    by = collections.defaultdict(list)
    for r in rows:
        by[r["day"][:7]].append(r)
    for m in sorted(by):
        R = by[m]
        ok = [r for r in R if r.get("ob") == "ok"]
        bc = collections.Counter(book_class(r) for r in R)
        tc = collections.Counter(trade_class(r) for r in R)
        brk = sum(r.get("brk", 0) for r in ok)
        msgs = sum(r.get("msgs", 0) for r in ok)
        tv = [r["trades"] for r in R if (r.get("trades") or {}).get("referee") == "vision" and r["trades"].get("ref_ids")]
        ref = sum(t["ref_ids"] for t in tv)
        miss = sum(t["cells"]["ours_only"] + t["cells"]["neither"] for t in tv)
        rows_all = sum(t["chft_rows"] for t in tv)
        good_ids = sum(t["cells"]["both"] + t["cells"]["chft_only"] for t in tv)
        zero = sum((r.get("trades") or {}).get("chft_zero_rows", 0) for r in R)
        trn = sum(1 for r in R if r.get("tr") == "ok")
        nr = sum(1 for r in R if r.get("why") == "random")
        md.append(f"| {m} | {len(R)} ({len(R) - nr} / {nr}) | {sum(1 for r in R if r.get('ob') != 'ok')} | {sum(1 for r in ok if r.get('snaps'))} | "
                  f"{sum(1 for r in ok if r.get('brk'))} | {pc(brk, msgs, 4)} | {sum(1 for r in ok if (r.get('silence_max_s') or 0) >= 60)} | "
                  f"{bc['usable']} / {bc['partly']} / {bc['broken']} | {sum(1 for r in R if r.get('tr') != 'ok')} | {pc(miss, ref, 3)} | "
                  f"{f(rows_all / max(1, good_ids + zero), 2)} × | {f(zero / max(1, trn), 1)} | {tc['usable']} / {tc['partly']} / {tc['broken']} |")
    md.append("")
    md.append("### Defective coin-hours (trading coin): file 404, chain breaks, or trade ids missing > 2 %\n")
    md.append("| coin | day | hour UTC | sample | book | breaks | breaks ÷ msgs | longest silence s | trades missing | missing runs | CHFT recv − E p99 ms |")
    md.append("|---|---|---|---|---|---|---|---|---|---|---|")
    for r in sorted(rows, key=lambda r: (r["day"], r["sym"], r["h"])):
        m = trade_miss(r)
        if r.get("ob") == "ok" and not r.get("brk") and (m is None or m <= 0.02):
            continue
        t = r.get("trades") or {}
        lat = r.get("recv_minus_E_ms")
        md.append(f"| {r['sym']} | {r['day']} | {r['h']} | {r.get('why', '')} | {r.get('ob')} | {f(r.get('brk'))} | {pc(r.get('brk', 0), r.get('msgs'), 1)} | "
                  f"{f(r.get('silence_max_s'))} | {pc(m, 1, 1) if m is not None else '–'} | {f(t.get('chft_missing_n_spans'))} | {f(lat[1], 0) if lat else '–'} |")
    md.append("")


def part3(flags, md):
    md.append("## Part 3 — TK-930 kept windows (data of TK-930 / 935 / 937 / 938 / 940 / 950) on defective hours\n")
    md.append("| events | n | event hour sampled | a chain break in the window's hours (TK-930 dropped windows with a break inside the window) | CHFT trade ids missing inside [t − 120 s, t + 60 s] | trade rows repeated (× > 1,5) |")
    md.append("|---|---|---|---|---|---|")
    for name, sel in (("trades: win", lambda r: r["ev"] == "trade" and r["out"] == "win"), ("trades: loss", lambda r: r["ev"] == "trade" and r["out"] != "win"),
                      ("held touches", lambda r: r["ev"] == "touch"), ("bot", lambda r: r["src"] == "bot")):
        R = [r for r in flags if sel(r)]
        md.append(f"| {name} | {len(R)} | {sum(1 for r in R if r['sampled'] == 'True')} | {sum(1 for r in R if int(r['hours_breaks']) > 0)} | "
                  f"{sum(1 for r in R if int(r['trades_missing_in_window']) > 0)} | {sum(1 for r in R if r['repeat'] and float(r['repeat']) > 1.5)} |")
    md.append("")
    bad = [r for r in flags if int(r["trades_missing_in_window"]) > 0 or (r["repeat"] and float(r["repeat"]) > 1.5)]
    if bad:
        md.append("| coin | event | outcome | day | t (ms) | missing ids in window | repeat × |")
        md.append("|---|---|---|---|---|---|---|")
        for r in sorted(bad, key=lambda r: r["t"]):
            md.append(f"| {r['sym']} | {r['ev']} {r['src']} | {r['out']} | {r['day']} | {r['t']} | {r['trades_missing_in_window']} | {r['repeat']} |")
        md.append("")


def main(d, outp):
    md = ["# TK-952 tables (generated by `tools/data/tk952/report.py`)\n"]
    r1 = load(os.path.join(d, "out1.jsonl"))
    h = {(r["sym"], r["day"]): r for r in load(os.path.join(d, "out1h.jsonl"))}  # re-run of BTC / ETH / ZEC (trades masked to fetched hours)
    r1 = [h.get((r["sym"], r["day"]), r) for r in r1]
    b = {(r["sym"], r["day"]): r for r in load(os.path.join(d, "out1b.jsonl"))}  # 07.12 re-run with our 09:48–12:02 UTC outage excluded
    r1 = [b.get((r["sym"], r["day"]), r) for r in r1]
    r2 = load(os.path.join(d, "out2.jsonl"))
    if r1:
        part1(r1, md)
    if r2:
        part2(r2, md)
    fp = os.path.join(d, "flags.csv")
    if os.path.exists(fp):
        import csv
        part3(list(csv.DictReader(open(fp))), md)
    open(outp, "w", encoding="utf-8").write("\n".join(md) + "\n")
    print(len(r1), len(r2))


if __name__ == "__main__":
    main(*sys.argv[1:])
