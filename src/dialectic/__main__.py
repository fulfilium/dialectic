"""Prints the surety of every claim in a tree file: `python -m dialectic TREE.toml`."""

import sys
from pathlib import Path

from dialectic.tree import read, surety

tree = read(Path(sys.argv[1]).read_text())
for name in tree.claims:
    print(f"{surety(tree, name):.3f}  {name}")
