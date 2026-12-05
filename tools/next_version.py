#!/usr/bin/env python3
"""Next semantic version from the last tag and the squash commit message.

    next_version.py v1.2.3 "feat: Neues Feature"  ->  1.3.0
"""
import re
import sys

last, msg = sys.argv[1].lstrip("vV"), sys.argv[2]
if last in ("", "none"):
    # first release: the version that is in Cargo.toml
    cargo = open("Cargo.toml").read()
    print(re.search(r'\[workspace\.package\][^\[]*?version = "([^"]+)"', cargo, re.S).group(1))
    sys.exit(0)
major, minor, patch = (int(x) for x in (last.split(".") + ["0", "0"])[:3])
title = msg.strip().splitlines()[0] if msg.strip() else ""
if "BREAKING CHANGE" in msg or re.match(r"^\w+(\(.+\))?!:", title):
    major, minor, patch = major + 1, 0, 0
elif re.match(r"^feat(\(.+\))?:", title):
    minor, patch = minor + 1, 0
else:
    patch += 1
print(f"{major}.{minor}.{patch}")
