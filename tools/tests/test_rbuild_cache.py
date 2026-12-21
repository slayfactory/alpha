"""TK-1057: tools/rbuild-cache.sh — the srv build cache keyed by the content of the build inputs (key, hit / miss, damaged entry, pruning),
plus a guard that the key's input list (Cargo.toml, Cargo.lock, rust-toolchain*, build.rs, .cargo, src) is the whole input of a `--bin` build:
no `include_*!` outside `src/` and no `env!` other than ALPHA_COMMIT / CARGO_* in non-test code. Needs bash + sha256sum + md5sum (Git Bash on Windows)."""
import os
import re
import shutil
import subprocess
import sys
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[2]
HELPER = REPO / "tools" / "rbuild-cache.sh"


def find_bash():
    """Git Bash next to git (on Windows `bash` on PATH may be WSL)."""
    try:
        ep = os.path.normpath(subprocess.run(["git", "--exec-path"], capture_output=True, text=True).stdout.strip())
    except OSError:
        ep = ""
    for up in range(1, 5) if ep else ():
        base = ep
        for _ in range(up):
            base = os.path.dirname(base)
        for sub in ("bin/bash.exe", "usr/bin/bash.exe", "bin/bash"):
            if os.path.isfile(os.path.join(base, sub)):
                return os.path.join(base, sub)
    return shutil.which("bash")


BASH = find_bash()
needs_bash = pytest.mark.skipif(BASH is None or shutil.which("sha256sum") is None, reason="bash + sha256sum needed")


class Box:
    """A fake source tree + a fake rustc / cc on PATH + a cache directory; every call runs a bash snippet with the helper sourced, under pipefail like the runner command file."""

    def __init__(self, root: Path):
        self.root = root
        self.tree = root / "tree"
        self.shim = root / "shim"
        self.cache = root / "cache"
        self.shim.mkdir()
        for name, text in (("rustc", 'echo "rustc ${FAKE_RUSTC_V:-1.93.1} (fake)"'), ("cc", 'echo "fakecc 1"')):
            p = self.shim / name
            p.write_text("#!/bin/sh\n" + text + "\n", newline="\n")
            p.chmod(0o755)
        for rel, text in (
            ("Cargo.toml", '[package]\nname = "alpha"\n'), ("Cargo.lock", "# lock 1\n"), ("rust-toolchain.toml", 'channel = "1.93.1"\n'),
            ("src/main.rs", "fn main() {}\n"), ("src/bin/alpha-x.rs", "fn main() {}\n"),
            ("docs/a.md", "doc\n"), ("kb/task/TK-1.md", "card\n"), ("tools/t.sh", "echo t\n"), (".claude/x.md", "x\n"),
        ):
            self.write(rel, text)

    def write(self, rel: str, text: str):
        p = self.tree / rel
        p.parent.mkdir(parents=True, exist_ok=True)
        p.write_text(text, newline="\n")

    def sh(self, script: str, **env):
        e = dict(os.environ)
        e.pop("RUSTFLAGS", None)
        e.update(PATH=str(self.shim) + os.pathsep + e.get("PATH", ""), RB_CACHE_DIR=self.cache.as_posix(), CC="cc")
        e.update({k: str(v) for k, v in env.items()})
        r = subprocess.run([BASH, "-c", f'set -o pipefail; . "{HELPER.as_posix()}"; cd "{self.tree.as_posix()}"; {script}'], env=e, capture_output=True, text=True)
        return r

    def key(self, *tags, **env) -> str:
        r = self.sh("rb_cache_key " + " ".join(tags or ("release", "alpha-x", "unknown")), **env)
        assert r.returncode == 0, r.stderr
        k = r.stdout.strip()
        assert re.fullmatch(r"[0-9a-f]{32}", k), r.stdout
        return k


@pytest.fixture()
def box(tmp_path):
    return Box(tmp_path)


def test_helper_has_no_single_quote():
    """The text is pasted into a command file that may run inside bash -c '...' (as tools/rbuild-install.sh)."""
    assert "'" not in HELPER.read_text(encoding="utf-8")


@needs_bash
def test_key_is_stable_and_ignores_mtime(box):
    k = box.key()
    assert box.key() == k
    os.utime(box.tree / "src" / "main.rs", (1_000_000_000, 1_000_000_000))   # mtime only, same bytes
    assert box.key() == k


@needs_bash
def test_key_ignores_files_that_are_not_build_inputs(box):
    k = box.key()
    box.write("docs/a.md", "another doc\n")
    box.write("kb/task/TK-2.md", "new card\n")
    box.write("tools/t.sh", "echo changed\n")
    box.write(".claude/x.md", "changed\n")
    assert box.key() == k


@needs_bash
def test_key_follows_every_build_input(box):
    """One bash call: the key before and after one appended line, for each input file."""
    rels = ["src/main.rs", "src/bin/alpha-x.rs", "Cargo.toml", "Cargo.lock", "rust-toolchain.toml"]
    loop = "; ".join(f'a=$(rb_cache_key release alpha-x unknown); echo "// one line" >> {r}; b=$(rb_cache_key release alpha-x unknown); echo "{r} $a $b"' for r in rels)
    r = box.sh(loop)
    assert r.returncode == 0, r.stderr
    rows = [ln.split() for ln in r.stdout.strip().splitlines()]
    assert [x[0] for x in rows] == rels
    assert all(len(x[1]) == 32 and x[1] != x[2] and len(x[2]) == 32 for x in rows), rows


@needs_bash
def test_key_follows_a_new_input_file_and_build_rs(box):
    r = box.sh('a=$(rb_cache_key release alpha-x unknown); echo "pub fn f() {}" > src/new_mod.rs; b=$(rb_cache_key release alpha-x unknown); '
               'echo "fn main() {}" > build.rs; c=$(rb_cache_key release alpha-x unknown); echo "$a $b $c"')
    a, b, c = r.stdout.split()
    assert len({a, b, c}) == 3


@needs_bash
def test_key_follows_tags_toolchain_and_flags(box):
    r = box.sh(
        'echo "base $(rb_cache_key release alpha-x unknown)"; echo "bin $(rb_cache_key release alpha-y unknown)"; echo "profile $(rb_cache_key p42 alpha-x unknown)"; '
        'echo "commit $(rb_cache_key release alpha-x abc123)"; '
        'echo "rustc $(FAKE_RUSTC_V=1.94.0 rb_cache_key release alpha-x unknown)"; echo "rustflags $(RUSTFLAGS=-Ctarget-cpu=native rb_cache_key release alpha-x unknown)"; '
        'echo "lto $(CARGO_PROFILE_RELEASE_LTO=fat rb_cache_key release alpha-x unknown)"; echo "incr $(CARGO_INCREMENTAL=1 rb_cache_key release alpha-x unknown)"; '
        'echo "home $(CARGO_HOME=/somewhere/else FAKE_OTHER=1 rb_cache_key release alpha-x unknown)"')
    k = dict(ln.split() for ln in r.stdout.strip().splitlines())
    assert all(len(v) == 32 for v in k.values()), r.stderr
    for name in ("bin", "profile", "commit", "rustc", "rustflags", "lto", "incr"):
        assert k[name] != k["base"], name
    assert len({k[n] for n in ("base", "bin", "profile", "commit", "rustc", "rustflags", "lto", "incr")}) == 8
    assert k["home"] == k["base"]   # unrelated environment is not in the key


@needs_bash
def test_key_fails_without_rustc(box):
    r = box.sh("PATH=/nonexistent; rb_cache_key release a b")
    assert r.returncode == 1 and r.stdout.strip() == ""


@needs_bash
def test_put_then_hit_then_damaged(box):
    k = box.key()
    binf = box.root / "built"
    binf.write_bytes(b"ELF-binary-1" * 100)
    assert box.sh(f"rb_cache_path {k}").returncode == 1                     # miss
    r = box.sh(f'rb_cache_put {k} "{binf.as_posix()}"')
    assert r.returncode == 0 and f"cache store {k}" in r.stderr
    r = box.sh(f"P=$(rb_cache_path {k}) && cmp \"$P\" \"{binf.as_posix()}\" && echo SAME")
    assert r.returncode == 0 and "SAME" in r.stdout and f"cache hit {k}" in r.stderr
    # a damaged entry (bytes differ from the md5 file) is a miss and is dropped
    (box.cache / k).write_bytes(b"truncated")
    r = box.sh(f"rb_cache_path {k}")
    assert r.returncode == 1 and "damaged" in r.stderr
    assert not (box.cache / k).exists() and not (box.cache / (k + ".md5")).exists()


@needs_bash
def test_half_written_entry_is_a_miss(box):
    k = box.key()
    box.cache.mkdir()
    (box.cache / k).write_bytes(b"binary without md5")
    assert box.sh(f"rb_cache_path {k}").returncode == 1


@needs_bash
def test_prune_keeps_the_newest_n_and_a_hit_refreshes(box):
    binf = box.root / "built"
    binf.write_bytes(b"x" * 64)
    keys = [f"{i:032x}" for i in range(1, 6)]
    puts = "; ".join(f'rb_cache_put {k} "{binf.as_posix()}" 2>/dev/null; touch -d @{1_000_000_000 + i * 100} "$(rb_cache_dir)/{k}.md5"' for i, k in enumerate(keys))   # k0 oldest ... k4 newest
    r = box.sh(f"{puts}; rb_cache_path {keys[0]} 2>/dev/null; RB_CACHE_MAX=3 rb_cache_prune", RB_CACHE_MAX=100)   # a hit on k0 makes it the newest (LRU)
    assert r.returncode == 0, r.stderr
    left = sorted(p.name for p in box.cache.iterdir())
    want = sorted([keys[0], keys[3], keys[4]] + [k + ".md5" for k in (keys[0], keys[3], keys[4])])
    assert left == want


@needs_bash
def test_prune_default_is_forty(box):
    binf = box.root / "built"
    binf.write_bytes(b"y" * 64)
    r = box.sh(f'for i in $(seq 1 42); do k=$(printf "%032x" $i); rb_cache_put $k "{binf.as_posix()}" 2>/dev/null; touch -d @$((1000000000 + i)) "$(rb_cache_dir)/$k.md5"; done; rb_cache_prune')
    assert r.returncode == 0, r.stderr
    assert len(list(box.cache.glob("*.md5"))) == 40 and len([p for p in box.cache.iterdir() if p.suffix != ".md5"]) == 40
    assert not (box.cache / f"{1:032x}").exists() and not (box.cache / f"{2:032x}.md5").exists() and (box.cache / f"{42:032x}").exists()   # the two oldest are gone


@needs_bash
def test_put_refuses_a_missing_or_empty_file(box):
    k = box.key()
    assert box.sh(f'rb_cache_put {k} "{(box.root / "nope").as_posix()}"').returncode == 1
    empty = box.root / "empty"
    empty.write_bytes(b"")
    assert box.sh(f'rb_cache_put {k} "{empty.as_posix()}"').returncode == 1
    assert box.sh(f"rb_cache_path {k}").returncode == 1


# ---- the guard: the key's input list is the whole input of a `--bin` build -------------------------------------------------

SRC = REPO / "src"
TEST_NAME = re.compile(r"^(tests?|.*_tests|tests_.*)$")   # tests.rs, foo_tests.rs, tests_gzip.rs; directories tests/, foo_tests/


def non_test_sources():
    for p in sorted(SRC.rglob("*.rs")):
        parts = p.relative_to(SRC).with_suffix("").parts
        if not any(TEST_NAME.match(x) for x in parts):
            yield p


def test_guard_no_include_outside_src_in_non_test_code():
    """`include_str!` / `include_bytes!` / `include!` in code that a `--bin` build compiles must stay inside src/ (the cache key hashes src/ only)."""
    bad = []
    for p in non_test_sources():
        for m in re.finditer(r'\binclude(?:_str|_bytes)?!\s*\(\s*"([^"]+)"', p.read_text(encoding="utf-8", errors="replace")):
            target = Path(os.path.normpath(p.parent / m.group(1)))
            try:
                target.relative_to(SRC)
            except ValueError:
                bad.append(f"{p.relative_to(REPO).as_posix()}: {m.group(1)}")
    assert not bad, "an input outside src/ is not in the cache key (tools/rbuild-cache.sh RB_CACHE_INPUTS): " + "; ".join(bad)


def test_guard_env_macros_are_known():
    """`env!` / `option_env!` read the build environment: only ALPHA_COMMIT (a key tag) and CARGO_* (cargo-set, fixed by Cargo.toml) may appear in non-test code."""
    bad = []
    for p in non_test_sources():
        for m in re.finditer(r'\b(?:option_)?env!\s*\(\s*"([^"]+)"', p.read_text(encoding="utf-8", errors="replace")):
            if m.group(1) != "ALPHA_COMMIT" and not m.group(1).startswith("CARGO_"):
                bad.append(f"{p.relative_to(REPO).as_posix()}: {m.group(1)}")
    assert not bad, "an environment variable outside the cache key (tools/rbuild-cache.sh): " + "; ".join(bad)


def test_guard_no_build_script_or_cargo_config_surprise():
    """Cargo.toml has no workspace / path dependency / [[bin]] path outside src/ (the key hashes src/ + the manifest + the lock)."""
    toml = (REPO / "Cargo.toml").read_text(encoding="utf-8")
    assert "[workspace]" not in toml and "path =" not in toml.replace("path = \"src/", "")


if __name__ == "__main__":
    sys.exit(pytest.main([__file__, "-q"]))
