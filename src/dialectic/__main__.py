"""Prints each claim of a tree file: `python -m dialectic TREE.toml`."""

import sys
from pathlib import Path

from dialectic.belief import belief, generality, word
from dialectic.tree import expected, fulfillment, read, usefulness

tree = read(Path(sys.argv[1]).read_text())
print("belief  likelihood              generality  cells  usefulness  claim")
for name, c in tree.claims.items():
    p = belief(c)
    mean, n = generality(c)
    print(f"{p:.3f}   {word(p):22}  {mean:.3f}       {n:.0f}      {usefulness(tree, name):.3f}       {name}")
print(f"goal, at the expected deliveries: {fulfillment(tree, expected(tree)):.3f}")
