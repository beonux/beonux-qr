#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2027 Sebastien Rousseau
# SPDX-License-Identifier: Apache-2.0 OR MIT
"""Asks for an example of every public function, and for a bench of every one that draws or encodes.

A function that is deprecated, or that only the tests can call, needs neither.
Those that draw or encode are called `to_...`, `...ed`, `...ed_with` or
`split`. The README names every example, and only those that there are.

    scripts/check_examples.py          compare
    scripts/check_examples.py --run    start every example too

Standard library only: `python3 -I` runs it.
"""

from __future__ import annotations

import re
import subprocess
import sys
import tempfile
import tomllib
from pathlib import Path

ROOT = Path(__file__).resolve().parent.parent
FUNCTION = re.compile(r"^ *pub (?:const )?fn (\w+)", re.MULTILINE)
WORKS = re.compile(r"^(?:try_)?to_|ed$|ed_with$|^split$")
SKIPPED = ("#[deprecated", "#[cfg(fuzzing)]")
# Names inside the crate: the program's options, and the reader for the tests.
INSIDE = ("src/program/", "src/code/read.rs")


def public() -> dict[str, str]:
    """Each public function that is not deprecated, and its file."""
    found = {}
    for path in sorted((ROOT / "src").rglob("*.rs")):
        name = path.relative_to(ROOT).as_posix()
        if name.startswith(INSIDE):
            continue
        text = path.read_text()
        for match in FUNCTION.finditer(text):
            # What stands between the function before it and this one.
            above = text[: match.start()].rpartition("\n\n")[2]
            if not any(mark in above for mark in SKIPPED):
                found[match[1]] = name
    return found


def named(texts: list[str], name: str) -> bool:
    """Whether one of the texts calls it, as a method or by its path."""
    return any(re.search(rf"(?:\.|::){name}\b", text) for text in texts)


def missing(functions: dict[str, str]) -> list[str]:
    """What has no example or no bench."""
    examples = [p.read_text() for p in (ROOT / "examples").glob("*.rs")]
    benches = [p.read_text() for p in (ROOT / "benches").glob("*.rs")]
    wrong = [f"{file}: `{name}` is in no example" for name, file in functions.items() if not named(examples, name)]
    timed = {name: file for name, file in functions.items() if WORKS.search(name)}
    wrong += [f"{file}: `{name}` is in no bench" for name, file in timed.items() if not named(benches, name)]
    print(f"{len(functions)} public functions with an example, {len(timed)} of them with a bench")
    return wrong


def listed(examples: list[dict]) -> list[str]:
    """Files, the manifest and the table in the README name the same examples."""
    files = {p.stem for p in (ROOT / "examples").glob("*.rs")} - {"support"}
    names = {example["name"] for example in examples}
    section = (ROOT / "README.md").read_text().partition("\n## Examples\n")[2].partition("\n## ")[0]
    rows = [line.split("|")[1] for line in section.splitlines() if line.startswith("| `")]
    table = {name for row in rows for name in re.findall(r"`(\w+)`", row)}
    wrong = [f"examples/{name}.rs: not in Cargo.toml" for name in sorted(files - names)]
    wrong += [f"README.md: does not name the example {name}" for name in sorted(names - table)]
    return wrong + [f"README.md: there is no example {name}" for name in sorted(table - names)]


def started(examples: list[dict]) -> list[str]:
    """Starts every example in a folder of its own. Each must end well."""
    subprocess.run(["cargo", "build", "--quiet", "--locked", "--examples", "--all-features"], cwd=ROOT, check=True)
    wrong = []
    with tempfile.TemporaryDirectory() as folder:
        for name in sorted(example["name"] for example in examples):
            program = ROOT / "target/debug/examples" / name
            end = subprocess.run([program], cwd=folder, capture_output=True, text=True, timeout=120)
            print(f"{name}: {'runs' if end.returncode == 0 else 'fails'}")
            if end.returncode:
                wrong.append(f"examples/{name}.rs: {end.stderr.strip()[-300:]}")
    return wrong


def main() -> int:
    examples = tomllib.loads((ROOT / "Cargo.toml").read_text())["example"]
    wrong = missing(public()) + listed(examples)
    if "--run" in sys.argv[1:]:
        wrong += started(examples)
    for line in wrong:
        print(line)
    return bool(wrong)


if __name__ == "__main__":
    sys.exit(main())
