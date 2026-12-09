#!/usr/bin/env python3
"""TK-955: every sample full-replay mismatch (validate955 full logs) -> is it before the first stored hour of a segment (no previous
hour file) and before every window that uses the hour? args: log files. stdout."""
import sys, re, ast, json, os, datetime
OUT, H = "/data/tk955/win", 3_600_000
W = {}
for l in open(f"{OUT}/meta.jsonl"):
    m = json.loads(l)
    for f in m.get("files") or []:
        W.setdefault(f, []).append(int(m["w0"]))
tot = ok = 0
for lg in sys.argv[1:]:
    for ln in open(lg):
        r = re.match(r"^(\S+) (\d{4}-\d\d-\d\d-\d\d) (\{.*?\}) rows \d+ first mismatches .*?: (\[.*\])$", ln.strip())
        if not r:
            continue
        sym, hn, cnt, bad = r.group(1), r.group(2), ast.literal_eval(r.group(3)), ast.literal_eval(r.group(4))
        n = cnt.get("level_set_diff", 0)
        if not n:
            continue
        h = int(datetime.datetime.strptime(hn, "%Y-%m-%d-%H").replace(tzinfo=datetime.timezone.utc).timestamp() * 1000)
        prev = datetime.datetime.fromtimestamp((h - H) / 1000, datetime.timezone.utc).strftime("%Y-%m-%d-%H")
        first = not os.path.exists(f"{OUT}/h/{sym}/{prev}.tk955")
        Ts = [b[0] for b in bad]
        w0 = min(W.get(f"{sym}/{hn}.tk955", [None]) or [None])
        good = first and len(Ts) == n and max(Ts) <= 0 and w0 is not None and w0 > h + max(Ts)
        tot += n
        ok += n if good else 0
        print(sym, hn, "mismatch times", n, "T−hour ms", Ts, "| previous hour file", "absent" if first else "PRESENT", "| first window starts", (w0 - h) // 1000 if w0 else None, "s after the hour ->", "before every window" if good else "CHECK")
print(f"TOTAL mismatch times {tot}, before the first stored hour and every window {ok}")
