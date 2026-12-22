"""TK-1057: the input list of the srv build cache key (tools/rbuild-cache.sh: Cargo.toml, Cargo.lock, rust-toolchain*, build.rs, .cargo, src) is the whole input
of a `--bin` build: no `include_*!` outside `src/` and no `env!` other than ALPHA_COMMIT / CARGO_* in non-test code. Reads text only, so a Rust landing can
run it on every diff of `src/`; the cache itself is tested in `test_rbuild_cache.py`."""
import os
import re
import sys
from pathlib import Path

import pytest

REPO = Path(__file__).resolve().parents[2]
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
