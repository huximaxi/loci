#!/usr/bin/env python3
"""L2 census: files and lines a person reads (the kit) and an auditor reads (the checker).

Counts tracked files (`git ls-files`) without CHANGELOG.md, lockfiles and test fixtures.
The kit is everything outside loci-cli/; the checker is the kit plus loci-cli/.
Report mode prints both counts against both bars and exits 0. The bars hold from 3.0,
when CI runs this with --enforce, which exits 1 when a count is over its bar.
The last line is one JSON object, so a later step can diff two runs.
Usage: python3 -I scripts/census.py [--enforce]
"""
import json
import subprocess
import sys
from pathlib import Path

BARS = {"kit": (60, 7500), "checker": (85, 24000)}
ROOT = Path(__file__).resolve().parent.parent


def read_surface():
    out = subprocess.run(["git", "-C", str(ROOT), "ls-files", "-z"],
                         capture_output=True, check=True).stdout.decode()
    return [f for f in out.split("\0") if f and f != "CHANGELOG.md"
            and not f.endswith("Cargo.lock") and "/tests/fixtures/" not in f]


def count(files):
    return [len(files), sum((ROOT / f).read_bytes().count(b"\n") for f in files)]


def main(argv):
    files = read_surface()
    counts = {"kit": count([f for f in files if not f.startswith("loci-cli/")]),
              "checker": count(files)}
    over = [k for k, (n, lines) in counts.items()
            if n > BARS[k][0] or lines > BARS[k][1]]
    for k, (n, lines) in counts.items():
        bar_n, bar_l = BARS[k]
        state = "OVER" if k in over else "ok"
        print(f"{k:8} {n:4} files {lines:6} lines   bar {bar_n} / {bar_l}   {state}")
    enforce = "--enforce" in argv
    if not enforce:
        print("report only: the bars are enforced from 3.0 (--enforce)")
    print(json.dumps({"census": "L2", **counts, "bars": BARS, "over": over}))
    return 1 if enforce and over else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
