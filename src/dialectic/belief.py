"""Belief in a claim: a prior updated by Bayes' rule in log-odds, with each piece of evidence a likelihood ratio.

A ratio is P(evidence | claim) / P(evidence | rival), on the coarse scale `RATIOS` (docs/design.typ, "Belief"). Evidence
read from the same runs (one `group`) counts once in each direction: within a group and a cell, a claim takes the
strongest ratio for it and the strongest against it. Each cell's belief starts from the claim's prior. The claim's
belief within its tested cells multiplies every cell's evidence into the prior; its generality is the mean of a Beta
distribution over cells that starts at the prior with the weight of two cells, Beta(2 prior, 2 (1 - prior)), and
adds each informative cell's belief as a fractional success.
"""

import math
from collections import defaultdict
from dataclasses import dataclass

RATIOS = (1 / 100, 1 / 20, 1 / 5, 1 / 2, 1.0, 2.0, 5.0, 20.0, 100.0)
"""The coarse likelihood ratios a piece of evidence may carry."""

WORDS = (
    (0.99, "virtually certain"),
    (0.90, "very likely"),
    (0.66, "likely"),
    (0.33, "about as likely as not"),
    (0.10, "unlikely"),
    (0.01, "very unlikely"),
    (0.0, "exceptionally unlikely"),
)
"""The IPCC's likelihood words, each with the lowest probability at which it is the narrowest that applies."""


@dataclass(frozen=True)
class Evidence:
    """One prediction's outcome or one paper, as it bears on one claim in one cell."""

    id: str
    """The prediction or paper."""
    cell: str
    """The cell of the claim's scope it was measured in."""
    group: str
    """The runs it reads: evidence from one group counts once in each direction."""
    ratio: float
    """P(evidence | claim) / P(evidence | rival), one of `RATIOS`."""


@dataclass(frozen=True)
class Claim:
    """A claim with its recorded prior and its evidence."""

    prior: float
    """The probability set before any evidence, in (0, 1)."""
    prior_by: str
    """Who set the prior."""
    prior_why: str
    """Why."""
    evidence: tuple[Evidence, ...]
    """What bears on it."""


def claim(name: str, table: dict) -> Claim:
    """Reads one claim's table and checks it once.

    Raises:
        ValueError: a prior outside (0, 1), a missing author or reason, or a ratio off the coarse scale.
    """
    prior = float(table["prior"])
    if not 0.0 < prior < 1.0:
        raise ValueError(f"{name}: a prior must lie strictly between 0 and 1, got {prior}")
    if not table.get("prior_by") or not table.get("prior_why"):
        raise ValueError(f"{name}: a prior needs who set it (prior_by) and why (prior_why)")
    evidence = tuple(Evidence(e["id"], e["cell"], e["group"], float(e["ratio"])) for e in table.get("evidence", ()))
    for e in evidence:
        if not any(math.isclose(e.ratio, r) for r in RATIOS):
            raise ValueError(f"{name}: {e.id} has ratio {e.ratio}, not one of 1/100, 1/20, 1/5, 1/2, 1, 2, 5, 20, 100")
    return Claim(prior, table["prior_by"], table["prior_why"], evidence)


def cell_ratios(c: Claim) -> dict[str, float]:
    """The combined likelihood ratio of each cell: per group, the strongest ratio for times the strongest against."""
    groups: dict[tuple[str, str], list[float]] = defaultdict(list)
    for e in c.evidence:
        groups[e.cell, e.group].append(e.ratio)
    cells: dict[str, float] = defaultdict(lambda: 1.0)
    for (cell, _), ratios in groups.items():
        cells[cell] *= max(1.0, *ratios) * min(1.0, *ratios)
    return dict(cells)


def posterior(prior: float, ratio: float) -> float:
    """The probability after multiplying the prior's odds by `ratio`."""
    odds = prior / (1 - prior) * ratio
    return odds / (1 + odds)


def belief(c: Claim) -> float:
    """The probability that the claim holds in the cells it was tested in."""
    return posterior(c.prior, math.prod(cell_ratios(c).values()))


def generality(c: Claim) -> tuple[float, float]:
    """The Beta mean over cells (the belief that it holds in the next cell of its scope) and its concentration."""
    beliefs = [posterior(c.prior, r) for r in cell_ratios(c).values() if r != 1.0]
    a = 2 * c.prior + sum(beliefs)
    b = 2 * (1 - c.prior) + sum(1 - x for x in beliefs)
    return a / (a + b), a + b


def word(p: float) -> str:
    """The narrowest IPCC likelihood word for a probability."""
    return next(w for floor, w in WORDS if p >= floor)
