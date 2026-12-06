#!/usr/bin/env python3
"""Next semantic version from the last tag and the commit messages since then.

    next_version.py v1.2.3 "feat: Neues Feature"  ->  1.3.0

The second argument holds every commit message since the last tag, each
followed by a line "---END---". The biggest bump of all commits wins, so a
feature that landed while an earlier release failed still bumps the minor
version.
"""
import re
import sys

SEP = "---END---"

last, log = sys.argv[1].lstrip("vV"), sys.argv[2]
if last in ("", "none"):
    # first release: the version that is in Cargo.toml
    cargo = open("Cargo.toml").read()
    print(re.search(r'\[workspace\.package\][^\[]*?version = "([^"]+)"', cargo, re.S).group(1))
    sys.exit(0)


def bump(msg):
    """0 = patch, 1 = minor, 2 = major"""
    title = msg.strip().splitlines()[0] if msg.strip() else ""
    if "BREAKING CHANGE" in msg or re.match(r"^\w+(\(.+\))?!:", title):
        return 2
    if re.match(r"^feat(\(.+\))?:", title):
        return 1
    return 0


msgs = [m for m in log.split(SEP) if m.strip()] or [""]
level = max(bump(m) for m in msgs)
major, minor, patch = (int(x) for x in (last.split(".") + ["0", "0"])[:3])
if level == 2:
    major, minor, patch = major + 1, 0, 0
elif level == 1:
    minor, patch = minor + 1, 0
else:
    patch += 1
print(f"{major}.{minor}.{patch}")
