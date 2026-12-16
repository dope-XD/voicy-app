"""Voicy accuracy test: compares what Voicy typed with what you read.

1. Open Voicy's Notes page.
2. Read every line of sentences.txt as one dictation, in order.
3. Run:  python scripts/eval/voicy_eval.py

It reads the newest entries from Voicy's history (history.db), pairs them
with the sentences in order, and reports word error rate (WER) per category:
English, Hinglish and mixed. Lower is better; under 5% is excellent.
"""

from __future__ import annotations

import os
import re
import sqlite3
import sys
from pathlib import Path

HERE = Path(__file__).resolve().parent


def history_db() -> Path:
    if sys.platform == "win32":
        base = Path(os.environ["APPDATA"])
    elif sys.platform == "darwin":
        base = Path.home() / "Library" / "Application Support"
    else:
        base = Path.home() / ".local" / "share"
    return base / "com.voicy.dictation" / "history.db"


def normalize(text: str) -> list[str]:
    text = text.lower().replace("’", "'")
    words = re.findall(r"[\w']+", text)
    # Spoken numbers and digits both count as right.
    nums = {
        "zero": "0", "one": "1", "two": "2", "three": "3", "four": "4", "five": "5",
        "six": "6", "seven": "7", "eight": "8", "nine": "9", "ten": "10",
        "twelve": "12", "das": "10", "do": "2",
    }
    return [nums.get(w, w) for w in words]


def edit_distance(a: list[str], b: list[str]) -> int:
    prev = list(range(len(b) + 1))
    for i, wa in enumerate(a, 1):
        cur = [i] + [0] * len(b)
        for j, wb in enumerate(b, 1):
            cur[j] = min(prev[j] + 1, cur[j - 1] + 1, prev[j - 1] + (wa != wb))
        prev = cur
    return prev[-1]


def main() -> None:
    cases = []
    for line in (HERE / "sentences.txt").read_text(encoding="utf-8").splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        cat, text = (p.strip() for p in line.split("|", 1))
        cases.append((cat, text))

    db = history_db()
    if not db.exists():
        sys.exit(f"No Voicy history at {db}")
    con = sqlite3.connect(f"file:{db}?mode=ro", uri=True)
    rows = con.execute(
        "SELECT COALESCE(post_processed_text, transcription_text) FROM transcription_history "
        "WHERE source_name IS NULL ORDER BY id DESC LIMIT ?",
        (len(cases),),
    ).fetchall()
    got = [r[0] or "" for r in reversed(rows)]
    if len(got) < len(cases):
        sys.exit(f"Need {len(cases)} dictations in history, found {len(got)}. Read all lines first.")

    totals: dict[str, list[int]] = {}
    misses = []
    for (cat, ref), hyp in zip(cases, got):
        r, h = normalize(ref), normalize(hyp)
        errs = edit_distance(r, h)
        t = totals.setdefault(cat, [0, 0])
        t[0] += errs
        t[1] += len(r)
        if errs:
            misses.append((errs / max(1, len(r)), ref, hyp))

    print("\nVoicy accuracy on your voice\n")
    all_e = all_n = 0
    for cat, (e, n) in totals.items():
        all_e += e
        all_n += n
        print(f"  {cat:<6}  WER {100 * e / n:5.1f}%   ({e} errors / {n} words)")
    print(f"  {'all':<6}  WER {100 * all_e / all_n:5.1f}%\n")
    if misses:
        print("Biggest misses:")
        for rate, ref, hyp in sorted(misses, reverse=True)[:8]:
            print(f"  {100 * rate:4.0f}%  said: {ref}\n         got:  {hyp}")
        print("\nTip: add names and terms Voicy missed on the Dictionary page.")


if __name__ == "__main__":
    main()
