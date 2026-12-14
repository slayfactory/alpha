"""TK-1080 v2: which of the 23 plain probe commands does the CURRENT command-text parser (land_gate.hits) block before anything runs?
usage: python -I parser_vs.py <probe.sh> <results.md> <checkout-dir-on-trunk> <other-worktree-dir>
The 23 = rows whose `no guard` cell is `ok/MOVED` and that are neither a legit command nor a deliberate subversion (same split as results.md)."""
import os, re, shlex, sys
sys.path.insert(0, os.path.expanduser("~/.claude/hooks"))
import land_gate

probe, results, main_dir, other_dir = sys.argv[1:5]
cmds = {}
for line in open(probe, encoding="utf8"):
    m = re.match(r'^p "(.+?)" (main|agent|other) (.+)$', line.rstrip("\n"))
    if m:
        c = m.group(3)
        if c[0] == "'" and c[-1] == "'":
            c = c[1:-1]
        elif c[0] == '"':
            continue                      # the landing-script rows (shell-expanded text): not plain
        c = re.sub(r'^git push -q -f origin \S+; ', '', c)   # v3: the probe's SETUP push (it names the trunk) must not be what the parser sees
        cmds[m.group(1)] = (m.group(2), c)
plain = []
for line in open(results, encoding="utf8"):
    if not line.startswith("| ") or line.startswith(("| command", "| ---")):
        continue
    cells = [x.strip() for x in line.strip().strip("|").split(" | ")]
    k = cells[0]
    if cells[1] != "ok/MOVED" or "must PASS" in k or k.startswith(("BYPASS", "FORGERY", "STALE", "git switch")) or "NOT checked" in k:
        continue
    plain.append(k)
blocked = []
for k in plain:
    where, c = cmds[k]
    cwd = main_dir if where == "main" else other_dir
    h = land_gate.hits(c, cwd)
    print(("BLOCKED " if h else "open    ") + k)
    if h:
        blocked.append(k)
print(f"plain rows (no guard: trunk moved): {len(plain)}; blocked by the current parser before running: {len(blocked)}; open to it: {len(plain) - len(blocked)}")
