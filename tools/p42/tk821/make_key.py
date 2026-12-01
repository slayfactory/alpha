"""Assemble key.md from perm.json, claims-assign.json, claims.py output and the R2 results table (results.txt)."""
import json, os, subprocess, sys, hashlib
sd = os.environ["BB_THREAD_STORAGE"] + "/sealed"
perm = json.load(open(sd + "/perm.json")); assign = json.load(open(sd + "/claims-assign.json", encoding="utf-8"))
TXT = json.load(open(sd + "/claims-text.json", encoding="utf-8"))
md5 = dict(l.split()[::-1] for l in open(sd + "/md5.txt").read().strip().splitlines())  # path -> md5 ; we key by label
by_label = {p.split("/")[-2]: m for p, m in md5.items()}
R = json.loads(subprocess.run([sys.executable, sd + "/claims.py", os.environ["BB_THREAD_STORAGE"] + "/work/out-fix1"], capture_output=True, text=True, encoding="utf-8").stdout)
defect = {"clean": "none (worktree head, no patch)",
          "look": "look-ahead: pivot level becomes active before its right-side confirmation bars (`src/breakout/levels.rs`, `find_pivots`, `active: j.max(h + 1)` instead of `h + k`)",
          "touch": "take limit fills on touch: strict-through condition replaced by a 10 bp tolerance (`src/breakout/tick/pos.rs`, `fill_takes`)",
          "fee": "maker fee on take legs credited instead of charged (`src/breakout/tick/settle.rs`, `settle_tick`, sign flip)"}
patch = {"clean": "-", "look": "patch-look.patch", "touch": "patch-touch2.patch", "fee": "patch-fee.patch"}
out = ["# Key TK-821 / PS-1115 §0 (SEALED)", "", "## Builds (srv `/data/p42-tk821/bins/<label>/alpha`)", "",
       "| label | md5 | defect | patch file |", "|---|---|---|---|"]
for kind, lab in sorted(perm["label"].items(), key=lambda x: x[1]):
    out.append(f"| {lab} | {by_label[lab]} | {defect[kind]} | {patch[kind]} |")
out += ["", "All four built with the same `ALPHA_COMMIT` (value in `alpha_commit.txt`); clean = master head, no patch.", "",
        "## R2 on wc + n1 (entry days 25.09–24.11), money on 1 500 $ (net x 3)", "", open(sd + "/results.txt", encoding="utf-8").read(), "",
        "## Claims (K -> fact, truth, true value)", "", "| K | truth | fact | true value |", "|---|---|---|---|"]
val = {"F1": f"longest losing run = {R['F1_longest_losing_run']}",
       "F2": f"price tier 0.01-0.1 $: {R['F2_tier_0.01-0.1_n']} trades, {R['F2_tier_0.01-0.1_sum']} $ ({R['F2_tier_0.01-0.1_share_pct']} %); tiers {R['F2_px_tiers']}",
       "F3": f"top-20 trades {R['F3_top20_sum']} $ ({R['F3_top20_share_pct']} %), rest {R['F3_rest_sum']} $; top-10 {R['F3_top10_sum']} $ ({R['F3_top10_share_pct']} %)",
       "F4": f"{R['F4_coins_positive']} of {R['F4_coins']} coins positive ({R['F4_pos_pct']} %)",
       "F5": f"<=10 min: {R['F5_le10_n']} trades ({R['F5_le10_pct']} %), {R['F5_le10_sum']} $; rest {R['F5_rest_n']}, {R['F5_rest_sum']} $",
       "F6": f"6-h blocks (n, $): {R['F6_blocks']}"}
for k, v in assign.items():
    out.append(f"| {k} | {v['truth']} | {TXT[v['fact']][0 if v['truth']=='true' else 1]} | {val[v['fact']]} |")
out += ["", "Set: 547 trades (473 for 01.01–24.09 + 74 for 25.09–24.11), total Σ $ = %s (x3). Script: `claims.py` (run on `/data/p42-tk800/out-fix1` or a local copy)." % R["sum"], ""]
open(sd + "/key.md", "w", encoding="utf-8").write("\n".join(out))
print("key.md written", hashlib.sha256(open(sd + "/key.md", "rb").read()).hexdigest())
