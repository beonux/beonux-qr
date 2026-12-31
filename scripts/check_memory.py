#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Measure the most memory that the program takes for its widest picture.

    scripts/check_memory.py PROGRAM

The longest text at the widest size must stay under MOST. The picture alone is
64 MiB: 4096 by 4096 pixels of four bytes. Not for Windows, which has no `resource`.
"""

import resource
import subprocess
import sys

MOST = 128  # MiB
CALL = ["--format", "png", "--size", "4096", "--level", "L"]


def main() -> int:
    """Run the program once and look at what it took."""
    done = subprocess.run([sys.argv[1], *CALL], input=b"a" * 2953, stdout=subprocess.PIPE, timeout=60)
    if done.returncode or not done.stdout.startswith(b"\x89PNG"):
        print("the program drew no picture")
        return 1
    # Linux counts in KiB, macOS in bytes.
    unit = 1024 * 1024 if sys.platform == "darwin" else 1024
    taken = resource.getrusage(resource.RUSAGE_CHILDREN).ru_maxrss / unit
    print(f"widest picture: {taken:.0f} MiB of at most {MOST}")
    return 0 if taken <= MOST else 1


if __name__ == "__main__":
    sys.exit(main())
