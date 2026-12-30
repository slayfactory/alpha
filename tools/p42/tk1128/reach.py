# Glue: TK-1128: reads the Rust sources and git log, prints which items and files the live entry points reach; the removals rest on the
# same-numbers gate (kb/task/TK-1128/used.md), not on this script. usage: python reach.py <tree with src/ and looks/> [out.tsv]
import os, re, subprocess, sys

ROOT = sys.argv[1]
TEST_NAME = re.compile(r"(^|/)(tests|testdata)(/|\.rs$)|_tests?(\.rs$|/)|(^|/)tests_\w+\.rs$")

# dispatcher files: what is cut from their text before the paths in it are followed
ARMS = {  # file: (enum, variants kept)
    "src/wickentry/book/mod.rs": [("BookCmd", {"Warm", "Walk", "StopNews"})],
    "looks/src/main.rs": [("Cmd", {"Assembly", "BounceGrid"})],
}
DEAD_IF = {  # file: `if` heads whose whole block is a finished study's dispatch
    "looks/src/assembly/mod.rs": [
        r"if a\.delay_tail", r"if a\.add_count", r"if let Some\(word\) = &a\.add\b", r"if a\.brake_road",
        r"if let Some\(word\) = &a\.brake_cell", r"if a\.brake\b", r"if a\.brake_gas", r"if let Some\(stage\) = &a\.score",
        r"if !a\.second_cells\.is_empty\(\)", r"if a\.after_fill", r"if a\.versions", r"if !variants\.is_empty\(\) && !a\.gaps",
    ],
    "looks/src/bgrid/mod.rs": [r'if a\.stage == "hand"', r'if a\.stage == "touch"', r'if a\.stage == "refused"',
                               r'if a\.stage == "quote"'],
}
DEAD_FIELDS = {
    "looks/src/assembly/mod.rs": {"delay_tail", "add_count", "add", "brake_road", "brake_cell", "brake", "brake_gas",
                                  "brake_launch", "brake_lines", "score", "after_fill", "versions"},
}
CUT_AFTER = {"looks/src/bgrid/mod.rs": r"ensure!\(\s*a\.stage == \"tables\""}  # the rest of run() is the `tables` study

# entry -> roots (file, item); item "*" = the whole file
E = "src/wickentry/"
ENTRIES = {
    "engine": [(E + "retune/driver.rs", "run"), (E + "retune/driver.rs", "RunArgs"), (E + "retune/driver.rs", "parse_blocks"),
               (E + "blowlist.rs", "run"), (E + "blowlist.rs", "Args"), (E + "crossed.rs", "load"), (E + "book/mod.rs", "run"),
               (E + "book/mod.rs", "BookCmd"), (E + "tape.rs", "open_from"), ("src/lib.rs", "*")],
    "reader": [("looks/src/assembly/mod.rs", "run"), ("looks/src/assembly/mod.rs", "Args"), ("looks/src/bgrid/mod.rs", "run"),
               ("looks/src/bgrid/mod.rs", "Args"), ("src/lib.rs", "*")],
    "site": [(f, "*") for f in ("looks/sitecount/src/lib.rs", "looks/sitecount/src/book.rs", "looks/sitecount/src/brake.rs",
             "looks/sitecount/src/cap.rs", "looks/sitecount/src/count.rs", "looks/sitecount/src/feed.rs",
             "looks/sitecount/src/wasm.rs", "looks/sitecount/src/bin/sitecount-cli.rs", "looks/sitecount/src/bin/dec28/main.rs",
             "looks/sitecount/src/bin/dec28/book.rs", "looks/sitecount/src/bin/dec28/sticks.rs",
             "looks/sitecount/src/bin/sizeplan/main.rs", "looks/sitecount/src/bin/sizeplan/data.rs",
             "looks/sitecount/src/bin/sizeplan/measure.rs", "looks/sitecount/src/bin/sizeplan/rule.rs")],
}
FASTTURN = [("looks/src/fastturn/mod.rs", "run"), ("looks/src/fastturn/mod.rs", "Args")]


def read(p):
    with open(os.path.join(ROOT, p), encoding="utf-8", errors="replace") as f:
        return f.read()


def strip_noise(s):
    """comments and string literals out, line count kept"""
    pat = re.compile(r'//[^\n]*|/\*.*?\*/|r#"(?:.|\n)*?"#|"(?:\\.|[^"\\])*"|\'(?:\\.|[^\'\\])\'', re.S)
    return pat.sub(lambda m: "" if m.group(0)[0] == "/" else '""' + "\n" * m.group(0).count("\n"), s)


def block_end(s, start):
    i = s.index("{", start)
    depth = 0
    for j in range(i, len(s)):
        depth += {"{": 1, "}": -1}.get(s[j], 0)
        if depth == 0:
            return j + 1
    return len(s)


def cut_blocks(s, heads):
    for h in heads:
        while True:
            m = re.search(h, s)
            if not m:
                break
            s = s[: m.start()] + s[block_end(s, m.start()):]
    return s


def arm_end(s, i):
    """the end of the match arm whose pattern ends at i"""
    depth, seen = 0, False
    while i < len(s):
        ch = s[i]
        if s.startswith("=>", i) and depth == 0:
            seen = True
        if ch in "{([":
            depth += 1
        elif ch in "})]":
            if depth == 0:
                return i
            depth -= 1
            if depth == 0 and seen and ch == "}":
                return i + 1
        elif ch == "," and depth == 0 and seen:
            return i + 1
        i += 1
    return i


def cut_variants(s, enum, keep):
    """drops the variants of `enum` and the match arms `enum::X` not in keep"""
    m = re.search(r"\benum %s\b" % enum, s)
    if m:
        a, b = s.index("{", m.start()) + 1, block_end(s, m.start()) - 1
        out, depth, item = [], 0, ""
        for ch in s[a:b] + ",":
            depth += {"{": 1, "(": 1, "[": 1, "}": -1, ")": -1, "]": -1}.get(ch, 0)
            if ch == "," and depth == 0:
                name = re.search(r"\b([A-Z]\w*)\s*($|[({])", re.sub(r"#\[[^\]]*\]", "", item).strip())
                if name and name.group(1) in keep:
                    out.append(item)
                item = ""
            else:
                item += ch
        s = s[:a] + ",".join(out) + s[b:]
    while True:
        arms = list(re.finditer(r"\n([ \t]+)%s::(\w+)\b" % enum, s))
        dead = [x for x in arms if x.group(2) not in keep]
        if not dead:
            return s
        x = dead[0]
        i = arm_end(s, x.end())
        s = s[: x.start()] + s[i:]



def text_of(p):
    s = strip_noise(read(p))
    s = re.sub(r"#\[cfg\(test\)\]\s*(pub(\([^)]*\))?\s+)?mod\s+\w+\s*;", "", s)
    s = cut_blocks(s, [r"#\[cfg\(test\)\]\s*(mod\s+\w+|fn\s+\w+|impl\b)[^;{]*\{"])
    for enum, keep in ARMS.get(p, []):
        s = cut_variants(s, enum, keep)
    s = cut_blocks(s, DEAD_IF.get(p, []))
    for f in DEAD_FIELDS.get(p, ()):
        s = re.sub(r"\n\s*(#\[[^\n]*\]\s*)*pub %s: [^\n]*," % f, "", s)
    if p in CUT_AFTER:
        m = re.search(CUT_AFTER[p], s)
        if m:
            s = s[: m.start()] + "}\n"
    return s


class Mod:
    def __init__(self, path, parent, moddir):
        self.path, self.parent, self.moddir = path, parent, moddir
        self.kids, self.alias = {}, None


files = {}


def load_tree(path, parent, is_root):
    d = os.path.dirname(path)
    stem = os.path.basename(path)[:-3]
    moddir = d if is_root or stem in ("mod", "lib", "main") else d + "/" + stem
    m = files.get(path) or Mod(path, parent, moddir)
    files[path] = m
    raw = read(path)
    for x in re.finditer(r'(?m)^[ \t]*(#\[cfg\(test\)\]\s*)?(#\[path\s*=\s*"([^"]+)"\]\s*)?(?:pub(?:\([^)]*\))?\s+)?mod\s+(\w+)\s*;', raw):
        name, over = x.group(4), x.group(3)
        cands = [os.path.normpath(os.path.join(d, over)).replace("\\", "/")] if over else [
            moddir + "/" + name + ".rs", moddir + "/" + name + "/mod.rs"]
        for c in cands:
            if os.path.isfile(os.path.join(ROOT, c)):
                m.kids[name] = c
                if not x.group(1):
                    load_tree(c, path, False)
                break
    return m


CRATES = {"alpha": "src/lib.rs", "sitecount": "looks/sitecount/src/lib.rs"}
CRATE_ROOTS = ["src/lib.rs", "looks/sitecount/src/lib.rs", "looks/src/main.rs", "src/main.rs",
               "looks/sitecount/src/bin/sitecount-cli.rs", "looks/sitecount/src/bin/dec28/main.rs",
               "looks/sitecount/src/bin/sizeplan/main.rs"]
for extra in ("looks/lots/src/lib.rs",):
    if os.path.isfile(os.path.join(ROOT, extra)):
        CRATES["alpha_rows"] = extra
        CRATE_ROOTS += [extra, "looks/lots/src/main.rs"]
bins = os.path.join(ROOT, "src/bin")
CRATE_ROOTS += ["src/bin/" + f for f in sorted(os.listdir(bins)) if f.endswith(".rs")]
root_of = {}
for r in CRATE_ROOTS:
    if os.path.isfile(os.path.join(ROOT, r)):
        before = set(files)
        load_tree(r, None, True)
        for f in set(files) - before:
            root_of[f] = r


def split_use(tree, prefix=()):
    tree = tree.strip()
    i = tree.find("{")
    if i >= 0:
        head = prefix + tuple(x for x in tree[:i].strip().strip(":").split("::") if x)
        inner, depth, item = tree[i + 1: tree.rindex("}")], 0, ""
        for ch in inner + ",":
            depth += {"{": 1, "}": -1}.get(ch, 0)
            if ch == "," and depth == 0:
                if item.strip():
                    yield from split_use(item, head)
                item = ""
            else:
                item += ch
        return
    alias = None
    m = re.match(r"(.*?)\s+as\s+(\w+)$", tree, re.S)
    if m:
        tree, alias = m.group(1), m.group(2)
    segs = prefix + tuple(x.strip() for x in tree.split("::") if x.strip())
    if segs and segs[-1] == "self":
        segs = segs[:-1]
    if segs:
        yield segs, alias or segs[-1]



USE = re.compile(r"(?m)^[ \t]*(pub(?:\([^)]*\))?\s+)?use\s+([^;]+);")
KEY = re.compile(r"^\s*(?:#!?\[(?:[^\[\]]|\[(?:[^\[\]]|\[[^\]]*\])*\])*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?"
                 r"(?:(?:unsafe|async|extern\s+\"\")\s+)*(const\s+fn|fn|struct|enum|trait|impl|type|const|static|use|mod|macro_rules|thread_local|[a-z_]+(?=!))(?!\w)")
PATH = re.compile(r"(?<![\w:.])((?:[A-Za-z_]\w*)(?:::[A-Za-z_]\w*)+)")
WORD = re.compile(r"(?<![\w.:'])([A-Za-z_]\w*)")


def split_items(s):
    """top-level items as (kind, text); the texts add up to the whole file"""
    out, start, depth, i = [], 0, 0, 0
    while i < len(s):
        ch = s[i]
        if ch in "{([":
            depth += 1
        elif ch in "})]":
            depth -= 1
        if depth == 0 and ch in ";}":
            chunk = s[start: i + 1]
            m = KEY.match(chunk)
            if m and not (ch == "}" and m.group(1) in ("const", "static", "use", "type")):
                out.append((m.group(1).replace("const fn", "fn"), chunk))
                start = i + 1
        i += 1
    if len(s[start:].strip()) > 40:
        sys.exit("reach.py: %d characters not split into items, from: %r" % (len(s[start:]), s[start:].strip()[:120]))
    if s[start:].strip() and out:
        out[-1] = (out[-1][0], out[-1][1] + s[start:])
    return out


def impl_names(text):
    head = text[: text.index("{")] if "{" in text else text
    head = head[head.index("impl") + 4:]
    depth, clean = 0, ""
    for ch in head.replace("->", ""):
        depth += {"<": 1, ">": -1}.get(ch, 0)
        if depth == 0 and ch != ">":
            clean += ch
    clean = clean.split(" where ")[0]
    trait, _, ty = clean.rpartition(" for ")
    ty = ty.strip().lstrip("&").strip()
    return ty, trait.strip()


class File:
    def __init__(self, p):
        self.items, self.lines, self.uses, self.impls, self.globs = {}, {}, {}, [], []
        head_lines = 0
        chunks = split_items(text_of(p))
        for kind, text in chunks:
            n = text.count("\n")
            for m in USE.finditer(text):
                for segs, al in split_use(m.group(2)):
                    if al == "*":
                        self.globs.append(segs[:-1])
                    else:
                        self.uses[al] = tuple(segs)
            if kind == "use" or (kind == "mod" and "{" not in text):
                head_lines += n
                continue
            if kind == "impl":
                ty, trait = impl_names(text)
                self.impls.append((tuple(x for x in re.split(r"::", ty) if x), trait, len(self.impls), text))
                continue
            m = re.search(r"\b(?:fn|struct|enum|trait|type|const|static|mod|macro_rules!)(?!\w)\s*(?:mut\s+)?([A-Za-z_]\w*)", text)
            name = m.group(1) if m else "*tl"
            self.items.setdefault(name, []).append((kind, text))
            self.lines[name] = self.lines.get(name, 0) + n
        self.head = head_lines
        for ty, trait, i, text in self.impls:
            name = ty[0] if len(ty) == 1 and ty[0] in self.items else "impl#%d" % i
            self.items.setdefault(name, []).append(("impl", text))
            self.lines[name] = self.lines.get(name, 0) + text.count("\n")


index = {p: File(p) for p in files}


def resolve(p, segs, depth=0):
    """the (file, item) a path leads to; item None = a module"""
    if depth > 8 or not segs or p not in index:
        return None
    f = index[p]
    head, rest = segs[0], tuple(segs[1:])
    if head == "crate":
        cur = root_of.get(p)
    elif head == "self":
        cur = p
    elif head == "super":
        cur = files[p].parent
        while rest and rest[0] == "super" and cur:
            cur, rest = files[cur].parent, rest[1:]
    elif head in f.items:
        return (p, head)
    elif head in files[p].kids and files[p].kids[head] in files:
        cur = files[p].kids[head]
    elif head in f.uses and f.uses[head] != (head,):
        return resolve(p, f.uses[head] + rest, depth + 1)
    elif head in CRATES and CRATES[head] in files:
        cur = CRATES[head]
    else:
        for g in f.globs:
            got = resolve(p, tuple(g) + tuple(segs), depth + 1)
            if got and got[1] == head:
                return got
        return None
    while cur and rest:
        name, rest = rest[0], rest[1:]
        c = index[cur]
        if name in c.items:
            return (cur, name)
        if name in files[cur].kids and files[cur].kids[name] in files:
            cur = files[cur].kids[name]
            continue
        if name in c.uses and c.uses[name] != (name,):
            return resolve(cur, c.uses[name] + rest, depth + 1)
        for g in c.globs:
            got = resolve(cur, tuple(g) + (name,) + rest, depth + 1)
            if got and got[1] == name:
                return got
        return None
    return (cur, None) if cur else None


ext_impls = {}  # (file, type) -> impl blocks of it written in other files
for p, f in index.items():
    for ty, trait, i, text in f.impls:
        if ty and "impl#%d" % i in f.items:
            t = resolve(p, ty)
            if t and t[1]:
                ext_impls.setdefault(t, []).append((p, "impl#%d" % i))


def reach(roots):
    seen, todo, opened, who = set(), [], set(), {}

    def add(t, by=None):
        if t and t[1] and t[0] in index and t[1] in index[t[0]].items and t not in seen:
            seen.add(t)
            who[t] = by
            todo.append(t)

    def open_file(p):
        # what comes with any item of a file: impls of foreign types and traits used by method calls
        if p in opened:
            return
        opened.add(p)
        f = index[p]
        for name, parts in f.items.items():
            if name.startswith("impl#") and not any(name == n for v in ext_impls.values() for q, n in v if q == p):
                add((p, name), (p, "*"))
        for al in f.uses:
            t = resolve(p, (al,))
            if t and t[1] and t[0] != p and any(k == "trait" for k, _ in index[t[0]].items.get(t[1], [])):
                add(t, (p, "*"))

    for p, name in roots:
        if p not in index:
            continue
        for n in (list(index[p].items) if name == "*" else [name]):
            add((p, n))
        if name == "*":
            open_file(p)
    while todo:
        t = todo.pop()
        p, name = t
        f = index[p]
        open_file(p)
        for x in ext_impls.get(t, []):
            add(x, t)
        body = USE.sub("", "\n".join(text for _, text in f.items[name]))
        for m in PATH.finditer(body):
            add(resolve(p, tuple(m.group(1).split("::"))), t)
        for w in set(WORD.findall(body)):
            if w in f.items:
                add((p, w), t)
            elif w in f.uses or f.globs:
                add(resolve(p, (w,)), t)
    return seen, who


by = {k: reach(v) for k, v in ENTRIES.items()}
by["fastturn"] = reach(ENTRIES["reader"] + FASTTURN)

def arms_of():
    """every subcommand arm (and dead `if` block) of the tree -> the files it reaches"""
    out = {}
    for p in files:
        raw = strip_noise(read(p))
        bodies = []
        for enum in re.findall(r"derive\([^)]*Subcommand[^)]*\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?enum\s+(\w+)", raw):
            for x in re.finditer(r"\n[ \t]+(?:%s|Self)::(\w+)\b" % enum, raw):
                bodies.append((x.group(1), raw[x.start(): arm_end(raw, x.end())]))
        for head in DEAD_IF.get(p, []):
            m = re.search(head, raw)
            if m:
                bodies.append((re.search(r"a\\?\.(\w+)", head).group(1), raw[m.start(): block_end(raw, m.start())]))
        for label, body in bodies:
            roots = [resolve(p, tuple(m.group(1).split("::"))) for m in PATH.finditer(body)]
            f = index[p]
            roots += [(p, w) if w in f.items else resolve(p, (w,)) for w in set(WORD.findall(body)) if w in f.items or w in f.uses]
            got = reach([t for t in roots if t and t[1] and t[0] != p])[0]
            key = "%s:%s" % (re.sub(r"^(looks/)?src/(bin/)?|/mod\.rs$|\.rs$", "", p), label)
            out.setdefault(key, set()).update(q for q, _ in got)
    return out


ARM_FILES = arms_of()


def arm_of(p):
    """the narrowest arms that reach a file"""
    hit = sorted((len(v), k) for k, v in ARM_FILES.items() if p in v)
    return " ".join(k for _, k in hit[:3]) + (" (+%d)" % (len(hit) - 3) if len(hit) > 3 else "")


everything = []
for d in ("src", "looks"):
    for base, _, names in os.walk(os.path.join(ROOT, d)):
        for n in names:
            if n.endswith(".rs") and "target" not in base:
                everything.append(os.path.relpath(os.path.join(base, n), ROOT).replace("\\", "/"))


def lines(p):
    return read(p).count("\n")


dates = {}
log = subprocess.run(["git", "-C", ".", "log", "--name-only", "--pretty=format:@%cs|%s", "--", "src", "looks"], capture_output=True,
                     encoding="utf-8", errors="replace").stdout
cur = ("", "")
for ln in log.splitlines():
    if ln.startswith("@"):
        cur = ln[1:].split("|", 1)
    elif ln:
        dates.setdefault(ln, [cur[0], cur[0], cur[1]])
        dates[ln][1], dates[ln][2] = cur[0], cur[1]  # oldest wins: who made it

rows = {}
for p in sorted(everything):
    n = lines(p)
    f = index.get(p)
    used, who, fn = 0, [], []
    if f:
        hit = {}
        for k in list(ENTRIES):
            names = {name for q, name in by[k][0] if q == p}
            if names:
                who.append(k)
            hit.update({name: k for name in names})
        fn = sorted(x for x in hit if not x.startswith("impl#"))
        if hit:
            used = sum(f.lines[x] for x in hit) + f.head
            if len(hit) == len(f.items):
                used = n
        elif p in CRATE_ROOTS and p in ("looks/src/main.rs", "src/bin/alpha-wickentry.rs"):
            used = -1  # a live binary's dispatcher: its live arms stay
    if used == -1:
        st = "dispatch"
    elif used == 0:
        ft = {name for q, name in by["fastturn"][0] if q == p}
        st = "fastturn-only" if ft else "not"
    else:
        st = "used" if used >= n * 0.9 else "partly"
    rows[p] = {"lines": n, "used": max(used, 0), "st": st, "who": "+".join(who), "fn": fn}
# a `mod.rs` above a used file stays, whatever it declares besides
for p in [p for p, v in rows.items() if v["used"] > 0]:
    q = files[p].parent if p in files else None
    while q:
        if rows[q]["used"] == 0 and rows[q]["st"] != "dispatch":
            rows[q]["st"] = "mods"
        q = files[q].parent
# a test file goes with the module it tests
for p, v in rows.items():
    if TEST_NAME.search(p):
        base = re.sub(r"/(tests|testdata)(/.*|\.rs)$", "", p)
        base = re.sub(r"_tests?(?=\.rs$|/)", "", base)
        owner = next((c for c in (base, base + ".rs", base + "/mod.rs", base + "/main.rs", base + "/lib.rs") if c in rows and c != p), None)
        # a test with no module of its name stays when it imports a sibling that stays
        kin = {os.path.dirname(p) + "/" + n for n in re.findall(r"\bsuper::(\w+)", read(p))}
        live = any(rows.get(c, {}).get("st") in ("used", "partly") for k in kin for c in (k + ".rs", k + "/mod.rs"))
        st = rows[owner]["st"] if owner else "used" if live else "not"
        v.update(st="test-of-" + st, who=owner or "?", used=0)

out = open(sys.argv[2], "w", encoding="utf-8", newline="\n") if len(sys.argv) > 2 else sys.stdout
out.write("file\tlines\tused_lines\tstatus\tentry\tfirst_date\tlast_date\tmade_by\tarm\n")
for p, v in rows.items():
    last, first, subj = dates.get(p, ["", "", ""])
    out.write(f"{p}\t{v['lines']}\t{v['used']}\t{v['st']}\t{v['who']}\t{first}\t{last}\t{subj[:90]}\t{arm_of(p) if v['used'] == 0 else ''}\n")

tot = {}
for p, v in rows.items():
    top = "/".join(p.split("/")[:2]) if p.startswith("src/") else "/".join(p.split("/")[:2]) if "sitecount" in p or "/lots/" in p else "looks/src"
    d = tot.setdefault(top, {"all": 0, "used": 0, "rest_in_used_files": 0, "test_of_used": 0, "dead_files": 0, "dead_tests": 0})
    d["all"] += v["lines"]
    d["used"] += v["used"]
    if v["st"] in ("used", "partly"):
        d["rest_in_used_files"] += v["lines"] - v["used"]
    elif v["st"] in ("test-of-used", "test-of-partly"):
        d["test_of_used"] += v["lines"]
    elif v["st"].startswith("test-of"):
        d["dead_tests"] += v["lines"]
    elif v["st"] not in ("dispatch", "mods"):
        d["dead_files"] += v["lines"]
    else:
        d["rest_in_used_files"] += v["lines"]
for top, d in sorted(tot.items()):
    print(top, " ".join(f"{k}={n}" for k, n in d.items()), file=sys.stderr)
for p, v in rows.items():
    if p.startswith(("src/breakout", "src/wickwalk", "src/wickfit", "src/wickwin", "src/wicknull", "src/collector")) and v["used"]:
        print("item", p, v["used"], "of", v["lines"], ":", " ".join(v["fn"]), file=sys.stderr)
