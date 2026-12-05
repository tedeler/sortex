#!/usr/bin/env python3
"""Write the version into the workspace Cargo.toml (and Cargo.lock)."""
import re
import subprocess
import sys

v = sys.argv[1]
p = "Cargo.toml"
s = open(p).read()
s = re.sub(r'(\[workspace\.package\][^\[]*?version = ")[^"]+(")', rf"\g<1>{v}\2", s, count=1, flags=re.S)
open(p, "w").write(s)
subprocess.run(["cargo", "update", "-w", "--offline"], check=False)
print(v)
