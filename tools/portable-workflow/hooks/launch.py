"""Hook launcher (TK-1099): `python -S launch.py <hook.py> [args...]` runs <hook.py> as `python -S <hook.py> [args...]` would, minus two costs that are paid on every tool call.

1. The compile of the hook source. A script run as `__main__` is never cached: `python -S alpha_hooks.py` parses all 568 lines (workflow_hooks.py: 1021) on every start, even when the
   early exit at the top of the file leaves at once. Here the source goes through the import system's own loader (`SourceFileLoader.get_code`: `__pycache__/<name>.cpython-3x.pyc` is read
   while its stamp, mtime + size, matches the source; otherwise the source is compiled and the pyc written), then runs with `__name__ == "__main__"`, `__file__`, `sys.argv` and
   `sys.path[0]` as the plain script run has them. The hook file is not touched and keeps every check, escape and fail-closed path it has.
2. The compile of the regular expressions. The hook modules compile ~130 patterns at import (50 of 85 ms of a PostToolUse call, measured 14.12). The compiled form of a pattern (the opcode
   list `re._compiler` hands to `_sre.compile`) is the same on every start, so it is kept in a marshal file (~/.claude/hook-regex-cache.marshal; HOOK_RX_CACHE=<file> moves it, =off
   switches it off) keyed by (pattern, flags) under the interpreter's own stamp (version, `_sre.MAGIC`, `_sre.CODESIZE`: another Python = the file is ignored) and replayed through
   `_sre.compile`. It is installed when the hook first imports `re` (a call that never imports it, the early exit, pays nothing). Any trouble with the file or a replay = a normal compile.

Nothing is imported at the top (the loader is already inside the interpreter; `importlib.machinery` alone costs 9 ms). A hook file that is missing / unreadable = a stderr line and exit 2,
the code `python missing.py` gives (blocking, as before). Any other failure is the hook's own: it handles it, or the traceback shows and the exit code is 1 (not blocking)."""
import sys

if len(sys.argv) < 2:
    sys.stderr.write("launch.py: usage: python -S launch.py <hook.py> [args...]\n")
    sys.exit(2)
_path = sys.argv[1]
_ext = sys.modules.get("_frozen_importlib_external")
_loader = getattr(_ext, "SourceFileLoader", None)
if _loader is None:  # an interpreter without the frozen import machinery: the public name (slower start, same result)
    from importlib.machinery import SourceFileLoader as _loader
_RX = {"cache": None, "new": {}, "path": None, "hdr": None}  # the regex cache of this process (None = not installed / off)
_RX_CAP, _RX_DEBUG = 1500, 128  # the file is dropped at 1500 entries; re.DEBUG patterns are never cached


def _rx_install(C):
    """`C` = the module `re._compiler`, just executed: put the cached `compile` in its place."""
    import os
    import marshal
    import _sre
    path = os.environ.get("HOOK_RX_CACHE") or os.path.join(os.path.expanduser("~"), ".claude", "hook-regex-cache.marshal")
    if path.lower() == "off":
        return
    hdr = (sys.hexversion, _sre.MAGIC, _sre.CODESIZE)
    cache = {}
    try:
        with open(path, "rb") as f:
            stamp, cache = marshal.load(f)
        if stamp != hdr or not isinstance(cache, dict):
            cache = {}
    except Exception:
        cache = {}
    real, new = C.compile, _RX["new"]

    class Spy:  # stands in for `_sre` while `real` runs: remembers the arguments of the one `_sre.compile` call it ends with
        args = None

        def __getattr__(self, name):
            return getattr(_sre, name)

        def compile(self, *a):
            Spy.args = a
            return _sre.compile(*a)
    spy = Spy()

    def compile(p, flags=0):
        if type(p) is not str or int(flags) & _RX_DEBUG:
            return real(p, flags)
        key = (p, int(flags))
        hit = cache.get(key)
        if hit is not None:
            try:
                return _sre.compile(p, hit[0], hit[1], hit[2], dict(hit[3]), hit[4])
            except Exception:
                pass
        C._sre = spy
        Spy.args = None
        try:
            r = real(p, flags)
        finally:
            C._sre = _sre
        a = Spy.args
        if a is not None and a[0] == p:
            new[key] = (int(a[1]), [int(x) for x in a[2]], int(a[3]), dict(a[4]), tuple(a[5]))
        return r
    C.compile = compile
    _RX.update(cache=cache, path=path, hdr=hdr)


def _rx_save():
    """Write the cache back when this process compiled patterns it did not find (merged with what other hook processes wrote meanwhile; atomic replace)."""
    if not _RX["new"] or _RX["cache"] is None:
        return
    import os
    import marshal
    path, merged = _RX["path"], {}
    try:
        with open(path, "rb") as f:
            stamp, disk = marshal.load(f)
        if stamp == _RX["hdr"] and isinstance(disk, dict):
            merged.update(disk)
    except Exception:
        pass
    merged.update(_RX["cache"])
    merged.update(_RX["new"])
    if len(merged) > _RX_CAP:  # patterns built from run data pile up: start over, the fixed ones come back on the next runs
        merged = dict(_RX["new"])
    tmp = "%s.%d.tmp" % (path, os.getpid())
    try:
        os.makedirs(os.path.dirname(path), exist_ok=True)
        with open(tmp, "wb") as f:
            marshal.dump((_RX["hdr"], merged), f)
        os.replace(tmp, path)
    except Exception:
        try:
            os.remove(tmp)
        except Exception:
            pass


class _AfterReCompiler:
    """Meta-path finder that fires once, for `re._compiler`: loads it normally, then installs the regex cache."""

    done = False  # the finder stays in sys.meta_path (removing it while the import system walks the list would skip a finder)

    @staticmethod
    def find_spec(name, path=None, target=None):
        if name != "re._compiler" or _AfterReCompiler.done:
            return None
        _AfterReCompiler.done = True
        spec = _ext.PathFinder.find_spec(name, path)
        if spec is None or spec.loader is None:
            return spec
        inner = spec.loader

        class Loader:
            def create_module(self, spec):
                return inner.create_module(spec)

            def exec_module(self, module):
                inner.exec_module(module)
                module.__loader__ = spec.loader = inner
                try:
                    _rx_install(module)
                except Exception:
                    pass
        spec.loader = Loader()
        return spec


if _path[:1] not in ("/", "\\") and _path[1:2] != ":":  # a relative path: absolute, as `python <hook.py>` makes __file__ (the harness passes absolute paths: no import then)
    import os
    _path = os.path.abspath(_path)
try:
    _code = _loader("__main__", _path).get_code("__main__")
except (OSError, ImportError) as _e:  # the source file is not there / not readable
    sys.stderr.write("launch.py: cannot read %s: %s\n" % (_path, _e))
    sys.exit(2)
sys.argv = sys.argv[1:]
sys.path[0] = _path[:max(_path.rfind("/"), _path.rfind("\\"))] or "/"  # the script's own folder, as `python <hook.py>` puts it first
if sys.platform != "win32":  # TK-1103: CPython on POSIX resolves the script's symlinks (readlink + realpath) before it takes the folder: macOS /var -> /private/var, a linked hook file -> where it lives
    import os
    sys.path[0] = os.path.dirname(os.path.realpath(_path)) or "/"
if _ext is not None and hasattr(_ext, "PathFinder"):
    sys.meta_path.insert(0, _AfterReCompiler)
try:
    exec(_code, {"__name__": "__main__", "__file__": _path, "__spec__": None, "__package__": None})  # what a script run has (without them `__spec__` would be the builtins' one)
finally:
    _rx_save()
