"""The laws a claim tree keeps."""

import itertools
from dataclasses import replace
from pathlib import Path

from dialectic.tree import read, surety

EXAMPLE = Path(__file__).parent.parent / "examples" / "heat_pump.toml"
SLACK = 1e-6


def test_a_failure_does_not_average_away() -> None:
    """A failure of strength f caps its claim, and every claim that needs it, at 1 - f, whatever the evidence says.

    The case that motivates it: seven agreeing runs and one failure average to 0.71 under an arithmetic mean, and to
    0.62 under a geometric one, so the failure would almost vanish (docs/design.typ, question 5).
    """
    example = read(EXAMPLE.read_text())
    for evidence, strength in itertools.product((0.0, 0.3, 0.8, 1.0), (0.0, 0.5, 0.9, 1.0)):
        tree = replace(example, evidence=dict.fromkeys(example.evidence, evidence), failures={"cold_snap": strength})
        for claim in ("saves_energy", "question"):
            value = surety(tree, claim)
            assert value <= 1 - strength + SLACK, f"{claim} at evidence {evidence}, failure {strength}: {value}"
