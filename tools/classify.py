#!/usr/bin/env python3
"""Differential test classifier & diff inspector for typst-blood.

Compares `_build/actual/<stage>/**/*.txt` against `goldens/<stage>/**/*.txt`,
reports exact byte-identical pass counts (`X / N`), and buckets top failure
signatures for rapid hill-climbing.

Usage:
  python3 tools/classify.py <stage> [limit=40]
  python3 tools/classify.py <stage> --diff <case-name-substring>
  python3 tools/classify.py <stage> --json
"""

from __future__ import annotations

import difflib
import json
import os
import re
import sys
from collections import OrderedDict
from pathlib import Path


def split_sections(path: Path) -> tuple[list[str], dict[str, list[str]]]:
    order: list[str] = []
    out: dict[str, list[str]] = {}
    if not path.exists():
        return order, out
    text = path.read_text(encoding="utf-8", errors="replace")
    name: str | None = None
    buf: list[str] = []
    for line in text.split("\n"):
        if line.startswith("=== "):
            if name is not None:
                if name not in out:
                    order.append(name)
                out[name] = buf
            name = line[4:]
            buf = []
        else:
            buf.append(line)
    if name is not None:
        if name not in out:
            order.append(name)
        out[name] = buf
    return order, out


KNOWN_RE_LIST = [
    re.compile(r'"(unknown variable `[^`]+`)"'),
    re.compile(r'"(type [a-z ]+ has no method `[^`]+`)"'),
    re.compile(r'"([^"]*not(?: yet)? ported[^"]*)"'),
    re.compile(r'"(cannot access fields on type [a-z ]+)"'),
]

RANGE_RE = re.compile(r"\b\d+\.\.\d+\b")
NUM_RE = re.compile(r"\d+")


def classify_diff(gl: list[str], al: list[str]) -> str:
    for line in al:
        for pat in KNOWN_RE_LIST:
            m = pat.search(line)
            if m:
                return m.group(1)

    if gl and gl[0].startswith("ok") and al and al[0] == "err":
        second = al[1] if len(al) > 1 else ""
        m = re.search(r'"([^"]+)"', second)
        if m:
            msg = NUM_RE.sub("N", m.group(1))[:90]
            return f"unexpected err: {msg}"

    min_len = min(len(gl), len(al))
    for i in range(min_len):
        if gl[i] != al[i]:
            g_line = RANGE_RE.sub("N..N", gl[i][:90])
            a_line = RANGE_RE.sub("N..N", al[i][:90])
            return f"golden: {g_line}  |  actual: {a_line}"

    return f"length differs (golden={len(gl)} actual={len(al)})"


def main() -> int:
    if len(sys.argv) < 2:
        print("usage: classify.py <stage> [limit | --diff <substr> | --json]", file=sys.stderr)
        return 2

    stage = sys.argv[1]
    gold_root = Path("goldens") / stage
    act_root = Path("_build/actual") / stage

    if not gold_root.exists():
        print(f"error: golden directory not found: {gold_root}", file=sys.stderr)
        return 2

    diff_filter: str | None = None
    json_mode = False
    limit = 40

    if len(sys.argv) >= 3:
        if sys.argv[2] == "--diff":
            diff_filter = sys.argv[3] if len(sys.argv) >= 4 else ""
        elif sys.argv[2] == "--json":
            json_mode = True
        else:
            limit = int(sys.argv[2])

    rels = sorted(p.relative_to(gold_root) for p in gold_root.rglob("*.txt"))

    total = 0
    passed = 0
    missing = 0
    failed = 0
    cats: dict[str, int] = {}
    examples: dict[str, str] = {}
    shown_diffs = 0

    for rel in rels:
        g_order, g_map = split_sections(gold_root / rel)
        _, a_map = split_sections(act_root / rel)
        for name in g_order:
            total += 1
            gl = g_map[name]
            al = a_map.get(name)
            if al is None:
                missing += 1
                continue
            if al == gl:
                passed += 1
                continue
            failed += 1

            if diff_filter is not None:
                if diff_filter in name or diff_filter in str(rel):
                    print(f"=== {rel} :: {name} ===")
                    for line in difflib.unified_diff(
                        gl, al, fromfile="golden", tofile="actual", lineterm="", n=3
                    ):
                        print(line)
                    shown_diffs += 1
                    if shown_diffs >= 5:
                        return 1
                continue

            key = classify_diff(gl, al)
            if key not in cats:
                cats[key] = 0
                examples[key] = f"{rel}::{name}"
            cats[key] += 1

    if diff_filter is not None:
        if shown_diffs == 0:
            print(f"No failing cases matching '{diff_filter}' (passed {passed}/{total})")
        return 0 if failed == 0 and missing == 0 else 1

    pct = (100.0 * passed / total) if total else 0.0
    if json_mode:
        ranked = sorted(cats.items(), key=lambda kv: (-kv[1], kv[0]))[:limit]
        print(
            json.dumps(
                {
                    "stage": stage,
                    "passed": passed,
                    "failed": failed,
                    "missing": missing,
                    "total": total,
                    "pct": round(pct, 2),
                    "top_buckets": [
                        {"count": c, "signature": k, "example": examples[k]}
                        for k, c in ranked
                    ],
                },
                indent=2,
            )
        )
        return 0

    print(f"Stage `{stage}`: {passed} / {total} byte-identical ({pct:.2f}%) | failed={failed} missing={missing}")
    if cats:
        print(f"\nTop failure buckets (showing up to {limit}):")
        for key, count in sorted(cats.items(), key=lambda kv: (-kv[1], kv[0]))[:limit]:
            print(f"{count:5d}  {key}   [{examples[key]}]")

    return 0 if (passed == total and total > 0) else 1


if __name__ == "__main__":
    sys.exit(main())
