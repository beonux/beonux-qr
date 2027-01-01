# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""scripts/check_versions.py: a tag is refused while a file names another version."""

import contextlib
import importlib.util
import io
import sys
import tempfile
import unittest
from pathlib import Path
from unittest import mock

SCRIPT = Path(__file__).resolve().parents[1] / "scripts/check_versions.py"
SPEC = importlib.util.spec_from_file_location("check_versions", SCRIPT)
check_versions = importlib.util.module_from_spec(SPEC)
SPEC.loader.exec_module(check_versions)


class CheckVersionsTests(unittest.TestCase):
    """A repository with a recipe for Fedora."""

    def check(self, spec):
        """The status and the words of the program for a recipe with this text."""
        root = Path(self.enterContext(tempfile.TemporaryDirectory()))
        (root / "pkg/fedora").mkdir(parents=True)
        (root / "Cargo.toml").write_text('[package]\nversion = "0.0.9"\n', encoding="utf-8")
        (root / "CHANGELOG.md").write_text("# Changelog\n\n## [0.0.9] - 2027-01-01\n", encoding="utf-8")
        (root / "pkg/fedora/qrc.spec").write_text(spec, encoding="utf-8")
        with mock.patch.object(check_versions, "ROOT", root), mock.patch.object(sys, "argv", ["check", "--readme", ""]), \
                contextlib.redirect_stdout(io.StringIO()) as said:
            status = check_versions.main()
        return status, said.getvalue()

    def test_a_fedora_recipe_of_another_version_is_refused(self):
        status, said = self.check("Name: qrc\nVersion:        0.0.8\n")
        self.assertEqual(status, 1)
        self.assertIn("pkg/fedora/qrc.spec names 0.0.8, and Cargo.toml 0.0.9", said)

    def test_a_fedora_recipe_of_this_version_passes(self):
        self.assertEqual(self.check("Name: qrc\nVersion:        0.0.9\n"), (0, "versions: 2 files name 0.0.9\n"))


if __name__ == "__main__":
    unittest.main()
