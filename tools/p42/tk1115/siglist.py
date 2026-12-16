#!/usr/bin/env python3
"""TK-1115 part LL — the signal list of the idea lane: a five-column file `id,sym,sig_ms,side,lp_e8` in EPOCH ms → the per-window file the engine reads (`breakout tick --ext-entries`, GRID ms).

The engine's `sig_ms` is ms from the grid start `P42_T0` of the window (00:00 UTC of that date); a list written by new code knows only the epoch. This helper is the one place of that conversion.

  siglist.py split     --list <file> --t0 YYYY-MM-DD --own LO,HI --out <csv> [--mode span|window] [--window w] [--symbols "A,B …"]
  siglist.py from-dump --dump <short-sigsx.csv> --t0 YYYY-MM-DD --out <csv>

split, `--mode span` (default; ONE list for all windows): a row goes to the window when its time is in [T0 + 14 days, end of the last owned day] — the grid's first signal day is 14 and the days up to the owned ones stay
  (phase 1 also has its signals there, they are in the table with the owned flag off); a row of the overlap of two windows goes to both (each window's table is built from the same list). `--mode window`: the file already
  belongs to ONE window (a phase-1 dump of that window, `from-dump`): every row inside the grid's signal days [T0 + 14 d, T0 + 74 d) is kept. Rows of the other side (`long`: the table producer is short-only) are counted and dropped. `--symbols` (the window's coin universe, comma or white space separated):
  a row of a coin outside it is counted and dropped (the engine stops on such a row before phase 1; phase 1 itself never signals a coin of another window's universe, and a list written over the whole exchange has them). Rows are written sorted by (grid ms, sym, id, lp_e8).
from-dump: the phase-1 candidate dump of a window (`P42_SIGSX=0:9999`: `sym,level,sig_ms,dist_e8,level_px_e8,…`, grid ms, EVERY candidate, the entry-rejected too) → the list in epoch ms (id = level, lp_e8 = level_px_e8, short).
The list of a new definition needs every candidate its definition produces, not only the ones that trade: the entry-rejected rows hold `kid` numbers and `n_entry_rej` of the table (TK-1115 part X).
"""
import argparse
import csv
import datetime as dt
import sys

HEADER = ["id", "sym", "sig_ms", "side", "lp_e8"]
DAY_MS = 86_400_000
START_DAY = 14  # `data.rs`: the portfolio books the grid days [START_DAY, START_DAY + COUNT_DAYS); phase 1 makes signals there only, a row outside them panics the portfolio run (the engine refuses it before phase 1)
COUNT_DAYS = 60


class ListError(Exception):
    pass


def t0_epoch_ms(date):
    """00:00 UTC of `YYYY-MM-DD`, epoch ms (the engine's grid start for `P42_T0=<date>`)."""
    d = dt.datetime.strptime(date, "%Y-%m-%d").replace(tzinfo=dt.timezone.utc)
    return int(d.timestamp()) * 1000


def read_list(path):
    """`id,sym,sig_ms,side,lp_e8` → [(id, sym, sig_ms, side, lp_e8)]; a malformed row stops with its line number (the engine's parser has the same rules)."""
    rows = []
    with open(path, encoding="utf-8", newline="") as f:
        rd = csv.reader(f)
        head = [c.strip() for c in next(rd, [])]
        if head != HEADER:
            raise ListError(f"{path}: the header is «{','.join(head)}», needed «{','.join(HEADER)}»")
        for n, r in enumerate(rd, start=2):
            if not r or all(not c.strip() for c in r):
                continue
            if len(r) != 5:
                raise ListError(f"{path}: line {n}: {len(r)} fields, needed 5")
            i, sym, ms, side, lp = (c.strip() for c in r)
            try:
                i, ms, lp = int(i), int(ms), int(lp)
            except ValueError as e:
                raise ListError(f"{path}: line {n}: {e}") from None
            if not 0 <= i <= 0xFFFFFFFF:
                raise ListError(f"{path}: line {n}: id {i} is not a u32")
            if side not in ("short", "long"):
                raise ListError(f"{path}: line {n}: side «{side}», needed short | long")
            if ms < 0 or lp <= 0:
                raise ListError(f"{path}: line {n}: sig_ms and lp_e8 must be positive")
            rows.append((i, sym, ms, side, lp))
    if not rows:
        raise ListError(f"{path}: no rows")
    return rows


def split(rows, t0_ms, own_hi_date=None, mode="span", universe=None):
    """The rows of one window, in grid ms: (kept rows [(id, sym, grid_ms, side, lp_e8)] sorted, counts dict). Raises on a repeated signal `(sym, id, ms)` (the engine's parser refuses it).
    `universe`: the window's coins (a set); a row of another coin is dropped and counted."""
    if mode not in ("span", "window"):
        raise ListError(f"mode {mode}: span | window")
    first = t0_ms + START_DAY * DAY_MS
    end = t0_ms + (START_DAY + COUNT_DAYS) * DAY_MS
    if mode == "span":
        if not own_hi_date:
            raise ListError("span mode needs the last owned day (--own LO,HI)")
        end = min(end, t0_epoch_ms(own_hi_date) + DAY_MS)
    cnt = dict(rows=len(rows), kept=0, before_start=0, after_end=0, long=0, not_in_universe=0)
    kept, seen = [], set()
    for i, sym, ms, side, lp in rows:
        if side != "short":
            cnt["long"] += 1
            continue
        if ms < first:
            cnt["before_start"] += 1
            continue
        if ms >= end:
            cnt["after_end"] += 1
            continue
        if universe is not None and sym not in universe:
            cnt["not_in_universe"] += 1
            continue
        key = (sym, i, ms)
        if key in seen:
            raise ListError(f"the signal (sym {sym}, id {i}, sig_ms {ms}) is repeated (one trade twice)")
        seen.add(key)
        kept.append((i, sym, ms - t0_ms, side, lp))
        cnt["kept"] += 1
    kept.sort(key=lambda r: (r[2], r[1], r[0], r[4]))
    return kept, cnt


def restricted_universe(universe, kept, extra=()):
    """TK-1115 part RS: the coins a window's engine run needs = the coins of its kept list rows + `extra` (the reference coins), cut from the window's universe `universe` (a list, its order kept: the
    engine sorts by name, so the relative order of the coins, and with it every tie between two coins, stays the one of the full universe). A coin of `extra` that the universe does not hold is left out."""
    need = {r[1] for r in kept} | set(extra)
    return [c for c in universe if c in need]


def write_list(path, rows):
    with open(path, "w", encoding="utf-8", newline="") as f:
        f.write(",".join(HEADER) + "\n")
        for r in rows:
            f.write(",".join(str(c) for c in r) + "\n")


def from_dump(path, t0_ms):
    """The phase-1 candidate dump (grid ms) → list rows in epoch ms, short side. `level_px_e8` is `side.s() · lp` = the real level price ×1e8 (positive)."""
    rows = []
    with open(path, encoding="utf-8", newline="") as f:
        rd = csv.reader(f)
        head = next(rd, [])
        want = ["sym", "level", "sig_ms", "dist_e8", "level_px_e8"]
        if head[:5] != want:
            raise ListError(f"{path}: the header starts «{','.join(head[:5])}», needed «{','.join(want)}»")
        for r in rd:
            if not r:
                continue
            rows.append((int(r[1]), r[0], int(r[2]) + t0_ms, "short", int(r[4])))
    if not rows:
        raise ListError(f"{path}: no rows")
    rows.sort(key=lambda r: (r[2], r[1], r[0]))
    return rows


def main(argv=None):
    ap = argparse.ArgumentParser(description=__doc__.split("\n")[0])
    sp = ap.add_subparsers(dest="cmd", required=True)
    s = sp.add_parser("split")
    s.add_argument("--list", required=True)
    s.add_argument("--t0", required=True, help="the window's P42_T0, YYYY-MM-DD")
    s.add_argument("--own", default="", help="LO,HI owned days (YYYY-MM-DD,YYYY-MM-DD); span mode ends at the end of HI")
    s.add_argument("--out", required=True)
    s.add_argument("--mode", default="span", choices=["span", "window"])
    s.add_argument("--window", default="?")
    s.add_argument("--symbols", default="", help="the window's coin universe (comma / white space separated); rows of other coins are dropped and counted")
    s.add_argument("--restrict-out", default="", help="TK-1115 part RS: write the comma-joined coins the window's run needs (coins of the kept rows + --restrict-extra, in the order of --symbols) to this file")
    s.add_argument("--restrict-extra", default="BTCUSDT,ETHUSDT", help="reference coins that stay in a restricted universe (when the window's universe holds them)")
    d = sp.add_parser("from-dump")
    d.add_argument("--dump", required=True)
    d.add_argument("--t0", required=True)
    d.add_argument("--out", required=True)
    a = ap.parse_args(argv)
    try:
        t0 = t0_epoch_ms(a.t0)
        if a.cmd == "split":
            hi = a.own.split(",")[1] if "," in a.own else None
            uni = set(a.symbols.replace(",", " ").split()) or None
            kept, c = split(read_list(a.list), t0, hi, a.mode, uni)
            if not kept:
                raise ListError(f"window {a.window}: no row of the list falls in the window (t0 {a.t0}, mode {a.mode})")
            write_list(a.out, kept)
            if a.restrict_out:
                full = a.symbols.replace(",", " ").split()
                if not full:
                    raise ListError("--restrict-out needs --symbols (the universe to cut from)")
                keep = restricted_universe(full, kept, a.restrict_extra.replace(",", " ").split())
                with open(a.restrict_out, "w", encoding="utf-8", newline="") as f:
                    f.write(",".join(keep) + "\n")
                print(f"siglist {a.window}: restricted universe {len(keep)} of {len(full)} coins", file=sys.stderr)
            print(
                f"siglist {a.window}: file rows {c['rows']}, kept {c['kept']} (grid ms = epoch ms - {t0}), before the first signal day {c['before_start']}, after the last owned day {c['after_end']}, long {c['long']} (dropped), not in the window's universe {c['not_in_universe']} (dropped)",
                file=sys.stderr,
            )
        else:
            rows = from_dump(a.dump, t0)
            write_list(a.out, rows)
            print(f"siglist from-dump: {len(rows)} rows, epoch ms = grid ms + {t0}", file=sys.stderr)
    except (ListError, ValueError, OSError) as e:
        print(f"siglist: {e}", file=sys.stderr)
        return 2
    return 0


if __name__ == "__main__":
    sys.exit(main())
