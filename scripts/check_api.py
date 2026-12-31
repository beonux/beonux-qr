# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: MIT OR Apache-2.0
"""A change that breaks the interface stands in the changelog as breaking.

Cargo lets every release below 0.1.0 break its users, so the tool alone would
never object. It is asked here as if none might, and what it finds needs an
entry in the newest section of the changelog that begins with "**Breaking".
"""

import re
import subprocess
import sys
from pathlib import Path

ASK = ["cargo", "semver-checks", "--release-type", "minor", "--default-features"]


def newest(changelog: str) -> str:
    """The first section, from its heading to the next one."""
    sections = re.split(r"(?m)^## \[", changelog)
    return sections[1] if len(sections) > 1 else ""


def verdict(code: int, told: str, section: str) -> tuple[int, str]:
    """The exit code and what to say, from the tool's answer."""
    if code == 0:
        return 0, "interface: nothing breaks"
    broken = re.findall(r"(?m)^--- failure (\w+)", told)
    if not broken:
        return 1, "interface: the tool itself failed"
    names = ", ".join(sorted(set(broken)))
    if re.search(r"(?m)^- \*\*Breaking", section):
        return 0, f"interface: breaks, and the changelog says so ({names})"
    return 1, f'interface: breaks ({names}), and no entry begins with "**Breaking"'


def main() -> int:
    """Ask the tool, print its words and judge them."""
    asked = subprocess.run(ASK, capture_output=True, text=True, check=False)
    told = asked.stdout + asked.stderr
    print(told)
    section = newest(Path("CHANGELOG.md").read_text(encoding="utf-8"))
    code, words = verdict(asked.returncode, told, section)
    print(words)
    return code


if __name__ == "__main__":
    sys.exit(main())
