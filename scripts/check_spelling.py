#!/usr/bin/env python3
# SPDX-FileCopyrightText: 2027 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Find words that are spelled wrong in the Markdown files of a repository.

    scripts/check_spelling.py          every Markdown file that Git knows
    scripts/check_spelling.py FILE...  these files

It knows words that are often written wrong, American spellings where the
pages are British, and a small word written twice. There is no dictionary, so
an unknown word passes. Code, links and words with a capital are left alone.
The shape of a page is the work of check_form.py.

Standard library only, so any repository can run it with `python3 -I`.
"""

from __future__ import annotations

import re
import subprocess
import sys
from pathlib import Path

FENCE = re.compile(r"^ *(`{3,}|~{3,})")
# What is not prose: code, addresses, tags of HTML.
CODE = re.compile(r"(`+).*?\1|\]\([^)]*\)|<[^>]*>|https?://\S+")
TWICE = re.compile(r"\b(a|an|and|as|at|be|for|in|is|it|of|on|or|the|to|with)\s+\1\b", re.IGNORECASE)
WRONG = {
    wrong: right
    for pair in """
    accomodate:accommodate acheive:achieve accross:across adress:address agressive:aggressive
    alot:a_lot apparant:apparent begining:beginning beleive:believe calender:calendar
    commited:committed comming:coming completly:completely concious:conscious definately:definitely
    dependancy:dependency desparate:desperate diffrent:different dissapear:disappear
    embarass:embarrass enviroment:environment existant:existent explicitely:explicitly
    febuary:February fourty:forty grammer:grammar guage:gauge garantee:guarantee
    immediatly:immediately independant:independent intial:initial lenght:length libary:library
    maintainance:maintenance maintenence:maintenance neccessary:necessary noticable:noticeable
    occured:occurred occurence:occurrence paramater:parameter persistant:persistent posession:possession
    prefered:preferred publically:publicly recieve:receive reccomend:recommend refered:referred
    relevent:relevant repositry:repository responsability:responsibility seperate:separate
    similiar:similar succesful:successful successfull:successful suprise:surprise teh:the
    threshhold:threshold tommorow:tomorrow truely:truly untill:until usefull:useful wich:which
    wierd:weird wether:whether writen:written
    behavior:behaviour center:centre centered:centred color:colour colored:coloured colors:colours
    favorite:favourite gray:grey honor:honour labeled:labelled license:licence organization:organisation
    organize:organise recognize:recognise customize:customise optimize:optimise minimize:minimise
    initialize:initialise catalog:catalogue defense:defence neighbor:neighbour
    """.split()
    for wrong, right in [pair.split(":")]
}
WORD = re.compile(r"[A-Za-z]+")


def check_words(lines: list[str]) -> list[tuple[int, str]]:
    """What is wrong with the words outside of code."""
    faults, fence = [], ""
    for number, line in enumerate(lines, 1):
        if mark := FENCE.match(line):
            fence = "" if fence and mark[1].startswith(fence) else fence or mark[1]
            continue
        if fence:
            continue
        prose = CODE.sub(" ` ", line)
        for word in WORD.findall(prose):
            if word in WRONG:
                faults.append((number, f'"{word}" for "{WRONG[word].replace("_", " ")}"'))
        faults += [(number, f'"{twice[0]}"') for twice in TWICE.finditer(prose)]
    return faults


def main() -> int:
    """Print every fault, and say how many pages were read."""
    names = sys.argv[1:]
    if not names:
        listed = subprocess.check_output(["git", "ls-files", "-z", "*.md"], text=True)
        names = [name for name in listed.split("\0") if name]
    count = 0
    for name in names:
        lines = Path(name).read_text(encoding="utf-8").splitlines()
        for number, fault in check_words(lines):
            print(f"{name}:{number}: {fault}")
            count += 1
    print(f"spelling: {len(names)} pages, {count} faults")
    return int(count > 0)


if __name__ == "__main__":
    sys.exit(main())
