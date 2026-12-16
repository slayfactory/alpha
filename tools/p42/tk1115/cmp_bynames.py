#!/usr/bin/env python3
"""TK-1115 part RS: compare two table SETS by coin NAME. A run with a restricted `--symbols` (RESTRICT_SYMS=1) builds the same tables as the full universe except for the coin index (the position of the coin in the
shorter universe list): `sym` of every SIG row of `xtable.bin` and the `syms` list of `xtable.json` / `xbatch.json`. The other files carry no index. Per window this compares

  xbatch.json, super/xtable.json   parsed, `syms` left out (the restricted list must be a subsequence of the full one: the relative order of the coins, and with it every tie, is the same)
  xmask.bin, super/xcols.bin, super/xcols.json   md5, byte for byte
  super/xtable.bin                 the restricted file with every `sym` rewritten to the position of the same NAME in the full universe, then md5 against the full file (a strict byte proof after one stated remap)

usage: cmp_bynames.py <full set dir> <restricted set dir> [windows…] [--canon <dir>]
       cmp_bynames.py manifest <set dir> <out.json>               the digests of a set (the set can be deleted after it)
       cmp_bynames.py compare-manifests <full.json> <restricted.json>
exit 0 = every window equal, 1 = a difference, 2 = a file is missing
--canon <dir>: for every EQUAL window also writes the restricted run's `xtable.bin`, `xtable.json`, `xbatch.json` as the full run would have (sym remapped, `syms` block replaced), so that `guard.py equiv` can pair the six files
of the full run with six files of byte-identical content (the other three files are the restricted run's own).
"""
import hashlib
import json
import os
import re
import struct
import sys

SIG_SIZE, SIG_AT, SYM_AT, HEAD = 72, 24, 64, 24


def md5b(b):
    return hashlib.md5(b).hexdigest()


def md5f(p):
    return md5b(open(p, "rb").read()) if os.path.exists(p) else None


def subseq_map(full, part):
    """position in `full` of every name of `part` (in order); None when `part` is not a subsequence of `full`."""
    out, j = [], 0
    for n in part:
        while j < len(full) and full[j] != n:
            j += 1
        if j == len(full):
            return None
        out.append(j)
        j += 1
    return out


def remap_table(restricted_bytes, idx_map):
    """`xtable.bin` of the restricted run with every SIG `sym` rewritten through `idx_map` (restricted position → full position)."""
    ver, n_sig = struct.unpack_from("<2I", restricted_bytes, 0)[0], struct.unpack_from("<5I", restricted_bytes, 4)[1]
    b = bytearray(restricted_bytes)
    for i in range(n_sig):
        o = SIG_AT + i * SIG_SIZE + SYM_AT
        (s,) = struct.unpack_from("<H", b, o)
        struct.pack_into("<H", b, o, idx_map[s])
    return bytes(b)


def pop_syms(j):
    """the `syms` list of a table json (top level, or under `tmpl` for xbatch.json); the rest is left for the comparison."""
    holder = j["tmpl"] if "tmpl" in j and isinstance(j["tmpl"], dict) and "syms" in j["tmpl"] else j
    return holder.pop("syms")


def window(full, rest, w):
    """→ (list of (file, verdict), all equal, the position map)."""
    res, ok = [], True
    fa, fb = os.path.join(full, w, "batch"), os.path.join(rest, w, "batch")
    jx = {}
    for name in ("xbatch.json", os.path.join("super", "xtable.json")):
        pa, pb = os.path.join(fa, name), os.path.join(fb, name)
        if not (os.path.exists(pa) and os.path.exists(pb)):
            return [(name, "MISSING")], False, None
        ja, jb = json.load(open(pa, encoding="utf-8")), json.load(open(pb, encoding="utf-8"))
        sa, sb = pop_syms(ja), pop_syms(jb)
        jx[name] = (sa, sb)
        same = ja == jb
        res.append((name, "equal but `syms`" if same else "DIFFERENT"))
        ok &= same
    sa, sb = jx["xbatch.json"]
    if jx[os.path.join("super", "xtable.json")] != (sa, sb):
        res.append(("syms", "xbatch.json and xtable.json hold different `syms`"))
        ok = False
    mp = subseq_map(sa, sb)
    if mp is None:
        res.append(("syms", "the restricted universe is NOT a subsequence of the full one"))
        return res, False, None
    res.append(("syms", f"restricted {len(sb)} of {len(sa)} coins, a subsequence of the full list"))
    for name in ("xmask.bin", os.path.join("super", "xcols.bin"), os.path.join("super", "xcols.json")):
        a, b = md5f(os.path.join(fa, name)), md5f(os.path.join(fb, name))
        v = "md5 equal" if a is not None and a == b else ("MISSING" if a is None or b is None else "DIFFERENT")
        res.append((name, v))
        ok &= v == "md5 equal"
    pa, pb = os.path.join(fa, "super", "xtable.bin"), os.path.join(fb, "super", "xtable.bin")
    if not (os.path.exists(pa) and os.path.exists(pb)):
        res.append(("super/xtable.bin", "MISSING"))
        return res, False, mp
    a = md5f(pa)
    b = md5b(remap_table(open(pb, "rb").read(), mp))
    res.append(("super/xtable.bin", "md5 equal after the remap of `sym`" if a == b else "DIFFERENT after the remap"))
    ok &= a == b
    return res, ok, mp


SYMS_RE = re.compile(r'"syms"\s*:\s*\[.*?\]', re.S)


def write_canon(full, rest, w, out):
    """The restricted run's three index-carrying files of window `w` written to `out/<w>/batch/…` as the FULL run would have written them: `xtable.bin` with `sym` remapped, the two json files with the `syms` block
    replaced by the full run's block (both are one serializer's output, so everything else is the same bytes when the tables are equal). `guard.py equiv` pairs these with the full run's files."""
    fa, fb = os.path.join(full, w, "batch"), os.path.join(rest, w, "batch")
    for name in ("xbatch.json", os.path.join("super", "xtable.json")):
        ta, tb = open(os.path.join(fa, name), encoding="utf-8", newline="").read(), open(os.path.join(fb, name), encoding="utf-8", newline="").read()
        ma, mb = SYMS_RE.findall(ta), SYMS_RE.findall(tb)
        if len(ma) != 1 or len(mb) != 1:
            raise SystemExit(f"{w}/{name}: {len(ma)} / {len(mb)} `syms` blocks, needed 1 each")
        dst = os.path.join(out, w, "batch", name)
        os.makedirs(os.path.dirname(dst), exist_ok=True)
        with open(dst, "w", encoding="utf-8", newline="") as f:
            f.write(tb.replace(mb[0], ma[0]))
    sa = json.load(open(os.path.join(fa, "xbatch.json"), encoding="utf-8"))["tmpl"]["syms"]
    sb = json.load(open(os.path.join(fb, "xbatch.json"), encoding="utf-8"))["tmpl"]["syms"]
    mp = subseq_map(sa, sb)
    if mp is None:
        raise SystemExit(f"{w}: the restricted universe is not a subsequence of the full one")
    dst = os.path.join(out, w, "batch", "super", "xtable.bin")
    with open(dst, "wb") as f:
        f.write(remap_table(open(os.path.join(fb, "super", "xtable.bin"), "rb").read(), mp))


def _nosyms(path):
    """(md5 of the json text with its `syms` block emptied, the `syms` list)."""
    text = open(path, encoding="utf-8", newline="").read()
    blocks = SYMS_RE.findall(text)
    if len(blocks) != 1:
        raise SystemExit(f"{path}: {len(blocks)} `syms` blocks, needed 1")
    return md5b(text.replace(blocks[0], '"syms": []').encode("utf-8")), json.loads("{" + blocks[0] + "}")["syms"]


def manifest(setdir):
    """Per window the digests that decide 'equal by coin name' — taken from the files themselves, so the set can be deleted at once (a pass keeps 3 GB of tables on tmpfs): the json files with an empty `syms`, the md5 of
    the mask / column files, `xtable.bin` with every `sym` set to 0, the md5 of the coin NAME of every row (in row order), and the `syms` list (to check that one universe is a subsequence of the other)."""
    out = {}
    for w in sorted(d for d in os.listdir(setdir) if os.path.isdir(os.path.join(setdir, d, "batch"))):
        b = os.path.join(setdir, w, "batch")
        jb, syms = _nosyms(os.path.join(b, "xbatch.json"))
        jt, syms2 = _nosyms(os.path.join(b, "super", "xtable.json"))
        raw = bytearray(open(os.path.join(b, "super", "xtable.bin"), "rb").read())
        n_sig = struct.unpack_from("<5I", raw, 4)[1]
        names = []
        for i in range(n_sig):
            o = SIG_AT + i * SIG_SIZE + SYM_AT
            names.append(syms[struct.unpack_from("<H", raw, o)[0]])
            struct.pack_into("<H", raw, o, 0)
        out[w] = {
            "syms": syms, "syms_agree": syms == syms2, "xbatch_nosyms": jb, "xtable_json_nosyms": jt, "xmask": md5f(os.path.join(b, "xmask.bin")),
            "xcols_bin": md5f(os.path.join(b, "super", "xcols.bin")), "xcols_json": md5f(os.path.join(b, "super", "xcols.json")),
            "xtable_sym0": md5b(bytes(raw)), "row_names": md5b("\n".join(names).encode("utf-8")), "n_sig": n_sig,
        }
    return out


def compare_manifests(full, rest):
    """→ (lines, number of windows equal by name, windows compared)."""
    lines, n_ok = [], 0
    wins = sorted(set(full) | set(rest))
    for w in wins:
        a, b = full.get(w), rest.get(w)
        if a is None or b is None:
            lines.append(f"{w}: DIFFERENT (window only in one set)")
            continue
        bad = [k for k in a if k not in ("syms",) and a[k] != b[k]]
        if not a["syms_agree"] or not b["syms_agree"]:
            bad.append("syms_agree")
        if subseq_map(a["syms"], b["syms"]) is None:
            bad.append("syms_not_a_subsequence")
        lines.append(f"{w}: {'EQUAL' if not bad else 'DIFFERENT ' + ','.join(bad)}  restricted {len(b['syms'])} of {len(a['syms'])} coins, {a['n_sig']} rows")
        n_ok += not bad
    return lines, n_ok, len(wins)


def main(argv):
    if len(argv) >= 3 and argv[1] == "manifest":
        with open(argv[3], "w", encoding="utf-8") as f:
            json.dump(manifest(argv[2]), f)
        return 0
    if len(argv) >= 4 and argv[1] == "compare-manifests":
        lines, n_ok, n = compare_manifests(json.load(open(argv[2], encoding="utf-8")), json.load(open(argv[3], encoding="utf-8")))
        print("\n".join(lines))
        print(f"windows {n}, equal by coin name {n_ok}")
        return 0 if n_ok == n else 1
    canon = None
    if "--canon" in argv:
        i = argv.index("--canon")
        canon = argv[i + 1]
        argv = argv[:i] + argv[i + 2:]
    if len(argv) < 3:
        print(__doc__)
        return 2
    full, rest = argv[1], argv[2]
    wins = argv[3:] or sorted(d for d in os.listdir(full) if os.path.isdir(os.path.join(full, d, "batch")))
    n_ok, missing = 0, 0
    for w in wins:
        res, ok, _ = window(full, rest, w)
        if canon and ok:
            write_canon(full, rest, w, canon)
        miss = any(v == "MISSING" for _, v in res)
        missing += miss
        n_ok += ok
        print(f"{w}: {'EQUAL' if ok else 'DIFFERENT'}  " + "; ".join(f"{n} {v}" for n, v in res if not ok or n == 'syms'))
    print(f"windows {len(wins)}, equal by coin name {n_ok}")
    return 2 if missing else (0 if n_ok == len(wins) else 1)


if __name__ == "__main__":
    sys.exit(main(sys.argv))
