# SPDX-FileCopyrightText: 2026 Sebastien Rousseau
# SPDX-License-Identifier: MIT OR Apache-2.0
"""What the check of the interface makes of the tool's answer."""

import sys
import unittest
from pathlib import Path

sys.path.insert(0, str(Path(__file__).parent.parent / "scripts"))

import check_api

FAILURE = "\n--- failure function_missing: gone ---\n"


class TheVerdict(unittest.TestCase):
    def test_a_break_without_an_entry_fails(self):
        code, words = check_api.verdict(1, FAILURE, "- **Faster.**\n")
        self.assertEqual(code, 1)
        self.assertIn("function_missing", words)

    def test_a_break_with_an_entry_passes(self):
        section = "- **Breaking: gone.**\n"
        self.assertEqual(check_api.verdict(1, FAILURE, section)[0], 0)

    def test_a_tool_that_crashes_is_no_pass(self):
        section = "- **Breaking: gone.**\n"
        self.assertEqual(check_api.verdict(101, "error: no network", section)[0], 1)

    def test_an_entry_of_an_older_release_does_not_count(self):
        log = "# C\n## [Unreleased]\n- new\n## [0.0.8]\n- **Breaking: old.**\n"
        self.assertNotIn("Breaking", check_api.newest(log))


if __name__ == "__main__":
    unittest.main()
