"""TK-1057: the input list of the srv build cache key (tools/rbuild-cache.sh: Cargo.toml, Cargo.lock, rust-toolchain*, build.rs, .cargo, src, looks, bot) is the whole input
of a `--bin` build: no `include_*!` outside `src/` and `looks/` and no `env!` other than ALPHA_COMMIT / CARGO_* in non-test code. Reads text only, so a Rust landing can
run it on every diff of `src/`; the cache itself is tested in `test_rbuild_cache.py`."""
import os
import re
import sys
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[2]
ROOTS = (REPO / "src", REPO / "looks")   # the library with its binaries and the workspace member of the study readers
TEST_NAME = re.compile(r"^(tests?|.*_tests|tests_.*)$")   # tests.rs, foo_tests.rs, tests_gzip.rs; directories tests/, foo_tests/


def non_test_sources():
    for root in ROOTS:
        for p in sorted(root.rglob("*.rs")):
            parts = p.relative_to(root).with_suffix("").parts
            if not any(TEST_NAME.match(x) for x in parts):
                yield p


def test_guard_no_include_outside_src_in_non_test_code():
    """`include_str!` / `include_bytes!` / `include!` in code that a `--bin` build compiles must stay inside src/ or looks/ (the cache key hashes only those)."""
    bad = []
    for p in non_test_sources():
        for m in re.finditer(r'\binclude(?:_str|_bytes)?!\s*\(\s*"([^"]+)"', p.read_text(encoding="utf-8", errors="replace")):
            target = Path(os.path.normpath(p.parent / m.group(1)))
            if not any(target.is_relative_to(root) for root in ROOTS):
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
    """Every workspace member is a build input of the key (tools/rbuild-cache.sh) and of the archive the clients send; no path dependency leaves them."""
    toml = (REPO / "Cargo.toml").read_text(encoding="utf-8")
    members = re.findall(r'"([^"]+)"', re.search(r"^members = \[([^\]]*)\]", toml, re.M).group(1))
    assert members == ["looks", "looks/sitecount", "looks/lots", "looks/botpage", "bot", "bot/wire", "bot/live", "bot/net", "bot/hands", "bot/guard", "bot/replay"]
    helper = (REPO / "tools" / "rbuild-cache.sh").read_text(encoding="utf-8")
    inputs = re.search(r"RB_CACHE_INPUTS:-([^}]*)\}", helper).group(1).split()
    for m in members:
        top = m.split("/")[0]  # a member under looks/ or bot/ is hashed and sent with that directory
        assert top in inputs
        for client in ("tools/p42/build-srv.sh", "tools/vps-check.sh"):
            assert re.search(r"ARCLIST=\(Cargo\.toml [^)]*\b%s\b[^)]*\)" % top, (REPO / client).read_text(encoding="utf-8")), client
    # Every path dependency of the root and of the members is the root itself or a member.
    for m in [".", *members]:
        for dep in re.findall(r'path\s*=\s*"([^"]*)"', re.sub(r"(?ms)^\[\[(?:bin|test|bench|example)\]\].*?(?=^\[|\Z)", "", (REPO / m / "Cargo.toml").read_text(encoding="utf-8"))):
            home = (REPO / m / dep).resolve()
            if (home / "Cargo.toml").is_file():
                assert home in [REPO.resolve(), *((REPO / x).resolve() for x in members)], (m, dep)
            else:
                assert dep.startswith("src/"), (m, dep)


if __name__ == "__main__":
    sys.exit(pytest.main([__file__, "-q"]))
