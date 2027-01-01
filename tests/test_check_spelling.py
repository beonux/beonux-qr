# SPDX-FileCopyrightText: 2027 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""scripts/check_spelling.py: a word that is spelled wrong is found."""

import importlib.util
import unittest
from pathlib import Path

SCRIPT = Path(__file__).resolve().parents[1] / "scripts/check_spelling.py"
SPEC = importlib.util.spec_from_file_location("check_spelling", SCRIPT)
check_spelling = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check_spelling)


class CheckSpellingTests(unittest.TestCase):
    """Single pages."""

    def words(self, text):
        """What is said about the words of a page."""
        return [fault for _, fault in check_spelling.check_words(text.split("\n"))]

    def test_code_links_and_names_keep_their_spelling(self):
        """Only prose is looked at."""
        page = "The `color` of [it](https://color.example/the/the) is the colour.\n```sh\nteh\n```\nA License"
        self.assertEqual(self.words(page), [])

    def test_a_wrong_word_is_found(self):
        """Each with the right one beside it."""
        self.assertEqual(self.words("We recieve a color."), ['"recieve" for "receive"', '"color" for "colour"'])
        self.assertEqual(self.words("It is the the end"), ['"the the"'])


if __name__ == "__main__":
    unittest.main()
