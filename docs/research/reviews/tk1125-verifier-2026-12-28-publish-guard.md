# TK-1125 verifier, 28.12.2026: the publish guard and one count for a month

Two branches, two verdicts. All numbers here are measured by me; nothing was changed on srv or in the branches.

## B. `t3/tk1125-publish-guard` @ 7cb3504b8fe1af540c9dfd71171d7db95685f4df - RETURN (the test only)

The code does what it says; one of its three tests cannot fail.

- **Finding.** `tools/p42/test_publish_guard.py:39` looks for the first «publish_guard.py» in `publish.sh` and finds it in the header comment (`publish.sh:3`), not in the call (`publish.sh:30`). I broke `publish.sh` three ways, the 3 tests stayed green each time:

| break | tests |
|---|---|
| the call of the guard deleted | 3 passed |
| the call moved after the last upload | 3 passed |
| `\|\| exit 2` replaced by `\|\| true` | 3 passed |
| the line «PUBLISH REFUSED …» deleted from `publish_guard.py` | 3 passed |
| the builder writes `index.html` again | 1 failed (good) |
| the guard lets every builder through | 1 failed (good) |

- **Mend (tried by me on a copy: right on `publish.sh` as it is, red on the first three breaks).** Drop the comment lines first, then take the line that starts with `python publish_guard.py`: it stands before the first `| ssh "${KEY[@]}"` and ends with `|| exit 2`. For the fourth: `run()` returns the output too, and `test_refusals` asserts «PUBLISH REFUSED» in it.
- **The root page cannot be replaced (pass).** The builder has one write, `tk593_page.py:63`, to `old.html`; the REMOTE block names no `index.html`; no other script of `tools/p42` writes the root.
- **The refusal is loud (pass).** The real `publish.sh --sha cd38bfe9b --rollback` with `ssh` replaced by a stub: «PUBLISH REFUSED, nothing uploaded: the builder of this SHA does not write old.html: it would overwrite the root page», exit 2, the stub never called. On today's live pages the guard lets the head's builder through (exit 0).
- **Text, no return.** `ml_page_update.sh:4` still says it rebuilds `index.html`.
- **CI on the head SHA:** GC 52175858356 and Quality 52175858322, success. Merges with master cleanly.

## A. `t3/tk1125-site-one-count` @ d3d17636348757a6f6a58002bf7ce40e0a78ed1a - LAND

- **By hand from the set files, version 4, partial compounding:**

| month, settings | start $ | net $ | % of start | fall | mean win / mean loss | trades |
|---|---|---|---|---|---|---|
| December, leverage 1.0, share 10 % | 13 931.76 | +111.75 | +0.8 | 205.09 $, 1.47 % | 1.009 | 150 |
| July, leverage 1.0, share 10 % | 7 374.30 | +1 421.77 | +19.3 | 172.51 $, 2.11 % | 1.687 | 226 |
| September, leverage 1.5, share 25 % | 13 740.10 | +1 144.57 | +8.3 | 344.86 $, 2.50 % | 1.301 | 313 |

  The page shows the same in the table, the side panel and the tooltip.
- **Other settings (pass).** 66 random mixes of version, leverage 1.0 - 2.0, take, share, deposit setting and month, each also with one coin and with the filter «24 h volume from 50 M$»: 5 874 numbers against my own count, 0 different. Only `sets/0-…` files were asked for, no page error.
- **The note's reason holds.** December alone +92.73 $ / 63.33 $ / 1.146 against +111.75 / 205.09 / 1.009 inside; 10 of 11 months differ.
- **`months.js` can fail (pass, one gap).** On broken pages: the old month files 20 of 33 different, the fall shifted by 0.1 point 33, a day cut from the month 30; unbroken 0. A wrong start deposit (`per.base` left at 500 $) stays 0 of 33: it moves only the chart's axis and the tooltip, which `months.js` does not read. My own count covers the tooltip.
- **Older books (pass).** `wk-risk`, `wk-line4`, `wk-macd-p`, `wk-macd-n`, `wk-macd-s` open with a table and trades, no error; `wk-step` falls to version 1.
- **Was so before, no return.** `wk-risk` with a month chosen shows an empty row of the month before and a row «Весь период»: its month starts at 20:00 UTC, the table (`index.html:571`) and the chart (`:594`) cut it by UTC. The numbers are the same as before.
- **CI on the head SHA:** GC 52177730376 and Quality 52177730294, success. Merges with master and with B cleanly.
- **Live page:** md5 968e0ace… = the file at the SHA; the way back `index.html.pre-one-count` is there.

## Beside the task

The disk of srv is full: `/dev/vda1` 394G, 378G used, 0 available. A publish or a run that writes there fails.

## Rule lines

- Scope vs owner words: A takes away the two texts he named, puts «Весь период» last and makes a month one number wherever it is read; nothing beyond that. B has no owner words: a guard after my RETURN of 28.12.
- Speed first: n/a, no run; the page loads one set file instead of one per month.
- Not checked: the chart's curve by numbers (looked at on two screenshots only), a full publish to the end, the take and ladder numbers inside the set files (checked in the two earlier looks).
