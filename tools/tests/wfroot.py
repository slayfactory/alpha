"""TK-1104: the ONE place the tests find the portable workflow tree.

alpha keeps the tree at `tools/portable-workflow/` (a sibling of `tools/tests/`) and edits and lands it there; the exported repository (slaywf, built by
`tools/slaywf_export.py`) has the tree at its root, the parent of `tests/`. A test takes its paths from here, never from its own `".."` arithmetic:
  PW    the tree: install.py, hooks/, bin/, agents/, skills/
  ROOT  the repository the tree lives in (alpha: the checkout; slaywf: the same folder as PW)
  IN_ALPHA  True when the tests run in the alpha layout."""
import os

HERE = os.path.dirname(os.path.abspath(__file__))
_ALPHA_TREE = os.path.abspath(os.path.join(HERE, "..", "portable-workflow"))
IN_ALPHA = os.path.isdir(_ALPHA_TREE)
PW = _ALPHA_TREE if IN_ALPHA else os.path.abspath(os.path.join(HERE, ".."))
ROOT = os.path.abspath(os.path.join(HERE, "..", "..")) if IN_ALPHA else PW
