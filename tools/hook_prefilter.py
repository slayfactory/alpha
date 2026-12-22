#!/usr/bin/env python3
"""The shell half of the PreToolUse early exit of `.claude/hooks/alpha_hooks.py` (TK-1099, portable and fail-closed since TK-1103).

    python tools/hook_prefilter.py --write    # regenerate .claude/hooks/prefilter.sh
    python tools/hook_prefilter.py --check    # exit 1 when the file differs from what the words of alpha_hooks.py give (tools/tests/test_hook_launch.py runs it)

alpha_hooks.py leaves at once, before it imports json / re, when the event is a PreToolUse whose text holds none of `_ALPHA_TRIGGERS + _CAP_TRIGGERS + _PY_PASS_TRIGGERS` (compared lower-case): about
half of the shell calls. That still costs a Python start per call (31 ms idle, 0.4 s under load); `prefilter.sh` makes the same decision inside the shell the harness starts anyway
(`bash -c "<command>"`; on a Mac `/bin/sh` is bash 3.2 in posix mode, on Debian dash, a login shell may be zsh), so those calls start no Python at all. The words are READ from
alpha_hooks.py (ast, never copied by hand) and written into the shell file; a word added there and not here would let a call skip a check, so the test compares the two and fails until
this tool is run. Nothing in alpha_hooks.py is edited or duplicated by hand.

The file is POSIX sh, nothing newer (TK-1103: the TK-1099 file used `read -N` and `${x,,}`, bash >= 4; macOS has bash 3.2, `read -N` failed there, Python got an EMPTY event and every call
passed, `git push --force` included). The event is read with `$(cat)`; the lower-case compare is a bracket pattern per letter (`[pP][uU][sS][hH]`: no `${x,,}`, no fork, no locale);
an event over CAP characters is not matched in the shell at all (a `case` over 1 MB took 7.5 s, past the hook timeout) and goes to Python. Every doubt goes to Python, never to a pass:
an event holding a character whose `str.lower()` is ASCII (U+0130, U+212A: `K`.lower() == "k") is handed on, an empty / unreadable / non-JSON event is a deny (exit 2) - Python on an empty event
passes - and the settings command denies when the file is missing, unreadable or did not set the event."""
import ast
import os
import sys

ROOT = os.path.abspath(os.path.join(os.path.dirname(__file__), ".."))
HOOK = os.path.join(ROOT, ".claude", "hooks", "alpha_hooks.py")
OUT = os.path.join(ROOT, ".claude", "hooks", "prefilter.sh")
NAMES = ("_ALPHA_TRIGGERS", "_CAP_TRIGGERS", "_PY_PASS_TRIGGERS")  # the three tuples the early exit of alpha_hooks.py tests
GUARD = '"agent_id"'  # the one early-exit word that is NOT a plain pass-to-Python word here: a subagent's call (В-327 child context guard) is sampled in the shell, see `render`
SAMPLE = 8  # one subagent call in SAMPLE reaches Python until its note has fired (the note is about SAMPLE calls late on average); env WORKFLOW_CTX_SAMPLE overrides (tests)
CAP = 8192  # characters: a longer event is not matched in the shell, Python decides (TK-1103; srv bash 5.2: +4 ms at 1.5 K, +13 ms at 8 K, +34 ms at 16 K, +80 ms at 32 K, 1 MB 7.5 s; dash on this PC 2 us per character per word)


def words(path=HOOK):
    """The early-exit words of alpha_hooks.py, lower-case, in file order, once each. Fails (SystemExit) when a tuple is not there: a renamed list must not turn the filter into a pass-all."""
    tree = ast.parse(open(path, encoding="utf-8").read())
    found, out = {}, []
    for node in tree.body:
        if isinstance(node, ast.Assign) and len(node.targets) == 1 and getattr(node.targets[0], "id", "") in NAMES:
            found[node.targets[0].id] = [e.value for e in node.value.elts if isinstance(e, ast.Constant) and isinstance(e.value, str)]
            if len(found[node.targets[0].id]) != len(node.value.elts):
                raise SystemExit(f"{path}: {node.targets[0].id} holds a non-literal item; prefilter.sh cannot copy it")
    missing = [n for n in NAMES if not found.get(n)]
    if missing:
        raise SystemExit(f"{path}: {', '.join(missing)} not found as a tuple of string literals - the early exit changed; update tools/hook_prefilter.py")
    for n in NAMES:
        for w in found[n]:
            if w.lower() not in out:
                out.append(w.lower())
    return out


def quote(word):
    return "'" + word.replace("'", "'\\''") + "'"


def pattern(word):
    """The case-insensitive `case` pattern of a lower-case ASCII word: a letter becomes `[xX]`, the rest stays quoted (`claude/*` keeps its `*` literal). Pure POSIX: no `${x,,}`."""
    if not word.isascii():
        raise SystemExit(f"early-exit word {word!r} is not ASCII; its upper-case form could not be matched by a bracket pattern - extend tools/hook_prefilter.py")
    out, run = [], ""
    for ch in word:
        if ch.isalpha():
            if run:
                out.append(quote(run))
                run = ""
            out.append("[%s%s]" % (ch.lower(), ch.upper()))
        else:
            run += ch
    if run:
        out.append(quote(run))
    return "*" + "".join(out) + "*"


def folds_to_ascii():
    """The non-ASCII characters whose `str.lower()` holds an ASCII character (U+0130 -> "i" + U+0307, U+212A KELVIN SIGN -> "k"): Python's lower-case compare sees a word in them, a bracket
    pattern would not. The shell hands an event with one of them to Python. Scans U+0080..U+1FFFF (every case mapping of Unicode is there; the test scans all of it)."""
    return [c for c in map(chr, range(0x80, 0x20000)) if any(ord(x) < 128 for x in c.lower())]


def render(ws):
    CAP1 = CAP + 1
    pats = "|".join(pattern(w) for w in ws if w != GUARD.lower())
    guard = GUARD.lower() in ws
    guard_block = f"""          # a native subagent's call that holds no other word (the child context guard, В-327): its note fires once, so a child that already got it, or a call the dice
          # skip (1 in {SAMPLE} goes on to Python), leaves here with no Python start (170 ms on Windows). An odd or empty agent_id, no $RANDOM (dash: always 0) = Python.
          case $HOOK_STDIN in
            *'"agent_id"'*)
              _r=${{HOOK_STDIN#*'"agent_id"'}}
              _r=${{_r#*:}}
              _r=${{_r#*'"'}}
              _id=${{_r%%'"'*}}
              case $_id in
                ''|.*|*[!A-Za-z0-9_.-]*) ;;
                *)
                  if [ -e "${{WORKFLOW_CTX_STATE:-${{HOME:-/nonexistent}}/.claude/ctx-child-fired}}/$_id" ]; then exit 0; fi
                  case ${{WORKFLOW_CTX_SAMPLE:-{SAMPLE}}} in ''|0|*[!0-9]*) _n={SAMPLE} ;; *) _n=${{WORKFLOW_CTX_SAMPLE:-{SAMPLE}}} ;; esac
                  if [ $((${{RANDOM:-0}} % _n)) -ne 0 ]; then exit 0; fi ;;
              esac ;;
            *) exit 0 ;;
          esac ;;"""
    folds = "|".join("*%s*" % quote(c) for c in folds_to_ascii())
    return f"""# GENERATED by tools/hook_prefilter.py from {" + ".join(NAMES)} of .claude/hooks/alpha_hooks.py - do not edit; `python tools/hook_prefilter.py --write` regenerates it and
# tools/tests/test_hook_launch.py fails while the two differ. Sourced by the PreToolUse command of .claude/settings.json (TK-1099): puts the event (stdin) into HOOK_STDIN and `exit 0`s - the same
# silent pass as the early exit at the top of alpha_hooks.py - when it is a PreToolUse whose text holds none of the {len(ws)} words (any letter case). Otherwise HOOK_STDIN is the whole event.
# POSIX sh (TK-1103) - the one bash-only line is behind a BASH_VERSION test and is bash 3.2 syntax: runs in bash 3.2 (macOS /bin/sh, posix mode), dash, zsh. An empty / unreadable event, or one with no `{{` in it (not a JSON object) = exit 2 (deny); an event over {CAP} characters, or with a character whose
# lower-case form is ASCII, is not matched here: Python gets it. Fail closed everywhere else too: the command in settings.json denies when this file is missing or leaves HOOK_STDIN empty.
HOOK_STDIN=
case ${{BASH_VERSION-}} in
  [3-9].*|[1-9][0-9].*)  # bash 3.2+: the `read` builtin takes the first {CAP1} characters without a fork (a fork is 70 ms in the Git Bash of Windows); -d '' = no line end, -n = at most that many
    IFS= read -r -d '' -n {CAP1} HOOK_STDIN
    case $? in
      0) HOOK_STDIN=$HOOK_STDIN$(cat) || HOOK_STDIN= ;;  # more to come (or a NUL byte ended the read): the rest through one cat
      1) ;;  # end of input: the whole event
      *) HOOK_STDIN= ;;  # a read error: no event
    esac ;;
  *) HOOK_STDIN=$(cat) || HOOK_STDIN= ;;  # dash, zsh, any other shell
esac
case $HOOK_STDIN in
  *'{{'*) ;;
  *) printf '%s\\n' 'prefilter.sh: the hook event is empty, unreadable or not a JSON object - call blocked (fail closed)' >&2; exit 2 ;;
esac
if [ "${{#HOOK_STDIN}}" -le {CAP} ]; then
  case $HOOK_STDIN in
    *'"PreToolUse"'*)
      case $HOOK_STDIN in
        {folds}|{pats}) ;;
        *)
{guard_block if guard else "          exit 0 ;;"}
      esac ;;
  esac
fi
"""


def main(argv):
    text = render(words())
    if "--write" in argv:
        open(OUT, "w", encoding="utf-8", newline="\n").write(text)
        print(f"wrote {OUT} ({len(text)} bytes)")
        return 0
    if "--check" in argv:
        have = open(OUT, encoding="utf-8", newline="").read() if os.path.exists(OUT) else None
        if have != text:
            print(f"{OUT} differs from the words of alpha_hooks.py: run `python tools/hook_prefilter.py --write`", file=sys.stderr)
            return 1
        print("prefilter.sh is current")
        return 0
    print(__doc__)
    return 2


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
