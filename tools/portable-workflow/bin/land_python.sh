# land_python.sh - sourced by both landing scripts (tools/land.sh, bin/land.sh): `land_pick_python` sets PY to the FIRST of `python python3 py` that can
# `import pytest` (the suite runner land_pytest.py runs `sys.executable -m pytest`, so an interpreter without pytest would print «No module named pytest»
# and a landing would read it as a failed test). None found = one loud refusal naming every candidate and why it was skipped; a missing pytest is never a test failure.
land_pick_python() {
  PY=""
  local c tried=""
  for c in python python3 py; do
    if ! command -v "$c" >/dev/null 2>&1; then tried="$tried $c (not on PATH);"
    elif ! "$c" -c "import sys" >/dev/null 2>&1; then tried="$tried $c (does not run);"
    elif ! "$c" -c "import pytest" >/dev/null 2>&1; then tried="$tried $c (no pytest);"
    else PY=$c; return 0; fi
  done
  echo "land.sh REFUSED: no python with pytest on PATH - tried:${tried%;}" >&2
  exit 1
}
