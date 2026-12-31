# SPDX-FileCopyrightText: 2026 Sebastien Rousseau and Beonux contributors
# SPDX-License-Identifier: MIT OR Apache-2.0
"""Check an installation below /usr: the files that belong there, and that the program draws. `--gone` checks that none is left."""

import subprocess
import sys
from pathlib import Path

stage = Path(sys.argv[1])
WANTED = {
    "usr/bin/qrc",
    "usr/share/bash-completion/completions/qrc",
    "usr/share/fish/vendor_completions.d/qrc.fish",
    "usr/share/licenses/beonux-qr/Apache-2.0.txt",
    "usr/share/licenses/beonux-qr/MIT.txt",
    "usr/share/man/man1/qrc.1",
    "usr/share/zsh/site-functions/_qrc",
}
wanted = set() if "--gone" in sys.argv else WANTED
found = {str(path.relative_to(stage)) for path in stage.rglob("*") if path.is_file()}
if found != wanted:
    raise SystemExit(f"installation: missing {sorted(wanted - found)}, not expected {sorted(found - wanted)}")
if not wanted:
    print("installation: nothing is left of it")
    raise SystemExit
call = [stage / "usr/bin/qrc", "--format", "svg"]
drawn = subprocess.run(call, input=b"https://example.com", capture_output=True, check=True).stdout
if not drawn.startswith(b"<svg"):
    raise SystemExit("the installed program draws no code")
print(f"installation: {len(found)} files, and the program draws")
