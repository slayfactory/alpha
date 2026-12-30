# Glue: TK-1128: reads the Rust sources of two revisions and lists the functions a test called in the old one and none calls in the
# new one while live code still calls them; names and paths only, no compile. Not seen: a function passed by name,
# `Display` / `FromStr`, a function tested only through a caller, a call with no assert. usage, from the repository root:
# python -I tools/p42/tk1128/untested.py <old rev> [new rev; default: the working tree]
import collections, pathlib, re, subprocess, sys

SCOPE = ("looks/", "src/wickentry/", "src/wickwalk/")
TEST_FILE = re.compile(r"(^|/)(tests|testdata)(/|\.rs$)|_tests?(\.rs$|/)|(^|/)tests_\w+\.rs$")
NOISE = re.compile(r'//[^\n]*|/\*.*?\*/|\bb?r(#*)".*?"\1|"(?:\\.|[^"\\])*"|\'(?:\\.[^\']*|[^\\\'\n])\'', re.S)
IMPL = re.compile(r"(?m)^\s*(?:unsafe\s+)?impl\b(?:<[^{(]*?>)?\s+(?:[\w:]+(?:<[^{]*?>)?\s+for\s+)?(?:\w+::)*(\w+)[^{;]*\{")
INLINE = re.compile(r"#\[cfg\(test\)\]\s*(?:#\[[^\]]*\]\s*)*(?:pub(?:\([^)]*\))?\s+)?mod\s+\w+\s*\{")
FN = re.compile(r"\bfn\s+(\w+)")
SELF = re.compile(r"\s*(?:<[^()]*?>)?\s*\(\s*(?:&\s*(?:'\w+\s+)?)?(?:mut\s+)?self\b")
CALL = re.compile(r"(?:\b(\w+)\s*::\s*|(\.)\s*)?\b(\w+)\s*(?:::\s*<[^()]*?>\s*)?\(|\b(\w+)\s*::\s*(\w+)\b(?!\s*(?:::|\(|!|\{))")


def sources(rev):
    if rev is None:
        names = subprocess.check_output(["git", "ls-files", "-co", "--exclude-standard", "--", "src", "looks", "tests"], text=True)
        return {p: pathlib.Path(p).read_text("utf-8") for p in names.split() if p.endswith(".rs") and pathlib.Path(p).is_file()}
    names = subprocess.check_output(["git", "ls-tree", "-r", "--name-only", rev, "--", "src", "looks", "tests"], text=True)
    paths = [p for p in names.split() if p.endswith(".rs")]
    raw = subprocess.run(["git", "cat-file", "--batch"], input="".join(f"{rev}:{p}\n" for p in paths).encode(),
                         capture_output=True, check=True).stdout
    out, at = {}, 0
    for p in paths:
        end = raw.index(b"\n", at)
        size = int(raw[at:end].split()[-1])
        out[p] = raw[end + 1:end + 1 + size].decode("utf-8")
        at = end + size + 2
    return out


def block_end(text, opening):
    depth = 0
    for i in range(opening, len(text)):
        depth += {"{": 1, "}": -1}.get(text[i], 0)
        if depth == 0:
            return i + 1
    return len(text)


def module(path):
    m = path[:-3]
    return m[:-4] if m.endswith("/mod") else m


def read(rev):
    """(definitions {(file, type, name): line}, test pieces [(module they test, text)], live texts {file: text}, methods)"""
    defs, tests, live, methods = {}, [], {}, set()
    for path, raw in sources(rev).items():
        text = NOISE.sub(lambda m: "\n" * m.group(0).count("\n") if m.group(0)[0] == "/" else '""', raw)
        if TEST_FILE.search(path):
            tests.append((module(path).rsplit("/", 1)[0], text))
            continue
        while m := INLINE.search(text):
            end = block_end(text, m.end() - 1)
            tests.append((module(path), text[m.start():end]))
            text = text[:m.start()] + "\n" * text[m.start():end].count("\n") + text[end:]
        live[path] = text
        impls = [(m.start(), block_end(text, m.end() - 1), m.group(1)) for m in IMPL.finditer(text)]
        for m in FN.finditer(text):
            owner = next((t for a, b, t in impls if a < m.start() < b), "")
            defs[(path, owner, m.group(1))] = text.count("\n", 0, m.start()) + 1
            if SELF.match(text, m.end()):
                methods.add((path, owner, m.group(1)))
    return defs, tests, live, methods


def imports(mod, text):
    """name -> the module it is imported from, for the `use super::` / `use crate::` lines of a test"""
    out = {}
    root = mod[:mod.index("src") + 3] if "src" in mod else mod
    for body in re.findall(r"\buse\s+((?:super|crate)::[^;]*);", text):
        head, _, group = body.partition("{")
        items = group.rstrip("} \n").split(",") if group else [head.rsplit("::", 1)[1]]
        path = head.strip().rstrip(":").split("::")
        if not group:
            path = path[:-1]
        base = root if path[0] == "crate" else mod
        for seg in path[1:]:
            base = base.rsplit("/", 1)[0] if seg == "super" else f"{base}/{seg}"
        for item in items:
            parts = [s for s in item.strip().split("::") if s]
            if parts and parts[-1] != "*":
                name = parts[-1].split(" as ")[0]
                out[name] = "/".join([base] + parts[:-1])
    return out


def called(defs, tests, methods, liberal):
    """the definitions the tests call, a call of a shared name resolved by its type or module; a method call on a value whose
    type the test does not name counts for every method of the name when `liberal`, else for none"""
    by_name = collections.defaultdict(list)
    for d in defs:
        by_name[d[2]].append(d)
    hit = set()
    for mod, text in tests:
        seen = imports(mod, text)
        own = {m.group(1) for m in FN.finditer(text)}
        words = set(re.findall(r"\w+", text))
        for m in CALL.finditer(text):
            qual, dot, name = m.group(1) or m.group(4), m.group(2), m.group(3) or m.group(5)
            found = by_name.get(name, [])
            if not found or re.search(r"\bfn\s+$", text[max(0, m.start() - 16):m.start()]):
                continue
            if qual == "Self":
                qual = None
            if dot:
                pick = [d for d in found if d in methods and d[1] in words] or [d for d in found if d in methods and liberal]
            elif qual and qual[0].isupper():
                pick = [d for d in found if d[1] == qual]
            elif name in own and not qual:
                continue
            else:
                at = seen.get(qual or name) or mod
                at = f"{at}/{qual}" if qual and qual not in seen and qual not in ("super", "crate") else at
                if qual and qual in seen:
                    at = f"{seen[qual]}/{qual}"
                free = [d for d in found if not d[1]]
                pick = ([d for d in free if module(d[0]) == at] or [d for d in free if module(d[0]).startswith(at + "/")]
                        or [d for d in free if module(d[0]).endswith("/" + (qual or ""))] or (free if len(free) == 1 else []))
            hit.update(pick)
    return hit


def main():
    old_defs, old_tests, _, old_methods = read(sys.argv[1])
    new_defs, new_tests, new_live, new_methods = read(sys.argv[2] if len(sys.argv) > 2 else None)
    gone = set()
    # both readings of an untyped method call, each set against itself: the wide one may hide a loss, the narrow one may miss one
    for liberal in (True, False):
        gone |= called(old_defs, old_tests, old_methods, liberal) - called(new_defs, new_tests, new_methods, liberal)
    lost = []
    for d in sorted(new_defs):
        path, owner, name = d
        if not path.startswith(SCOPE) or d not in gone:
            continue
        uses = sum(len(re.findall(rf"(?<!\bfn )\b{name}\b", t)) for t in new_live.values())
        if uses:
            lost.append(f"{path}:{new_defs[d]}  {owner + '::' if owner else ''}{name}")
    print("\n".join(lost))
    print(f"{len(lost)} functions lost their test")


main()
