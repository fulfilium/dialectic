"""The laws a claim's belief keeps."""

import itertools
from dataclasses import replace

from dialectic.belief import Claim, Evidence, belief

PRIOR = Claim(0.3, "a tester", "a neutral start", ())


def test_a_run_counts_once_in_each_direction() -> None:
    """Evidence from one group of runs moves a belief once for and once against, whatever its order or repetition.

    The guard is against counting one run many times: several predictions read from the same seed group, or eight
    learners that share data, are one piece of evidence (docs/design.typ, question 4).
    """
    base = (
        Evidence("for", "mild", "runs", 5.0),
        Evidence("against", "mild", "runs", 1 / 2),
        Evidence("elsewhere", "cold", "other-runs", 20.0),
    )
    expected = belief(replace(PRIOR, evidence=base))
    extras = (
        Evidence("repeat", "mild", "runs", 5.0),
        Evidence("weaker", "mild", "runs", 2.0),
        Evidence("weaker-against", "mild", "runs", 1 / 2),
        Evidence("blank", "mild", "runs", 1.0),
    )
    for k in range(len(extras) + 1):
        for added in itertools.combinations(extras, k):
            for order in itertools.permutations(base + added):
                value = belief(replace(PRIOR, evidence=order))
                assert abs(value - expected) < 1e-12, f"{[e.id for e in order]}: {value} against {expected}"
