"""A question's goal tree, composed with Fulfillment Priority Logic, and the usefulness and price it gives a claim.

A tree file has a `claim` table (each claim's prior and evidence, read by `belief.claim`, and `delivers`: the
fulfillment the goal gets from the claim if it holds) and a `goal`: `all = [...]` (every part, reliably) or
`any = [...]` (some part, possibly), with an optional exponent `p` (default -inf: the minimum or the maximum). A part
is a claim's name or a nested goal table.

The goal is evaluated by the FPL package on each claim's expected delivery, its belief times what it delivers. A
claim's usefulness is the goal with the claim delivering, less the goal without it. The price of a test is
1 - usefulness x the expected movement of the claim's belief, the movement computed from the test's registered
likelihoods: low is urgent, as in Prodrome (docs/design.typ, "Usefulness and urgency").
"""

import math
import tomllib
from dataclasses import dataclass
from typing import Literal, assert_never

from fulfillment_priority_logic import And, Formula, Or, Var, evaluate

from dialectic.belief import Claim, belief, claim, posterior

type Rule = Literal["all", "any"]
"""How a goal's parts compose: `all` reliably, `any` possibly."""

RULES: tuple[Rule, ...] = ("all", "any")
"""Every rule."""


@dataclass(frozen=True)
class Goal:
    """A node of the goal tree."""

    rule: Rule
    """How its parts compose."""
    parts: tuple["Goal | str", ...]
    """Nested goals and claim names."""
    p: float
    """The exponent of the mean."""


@dataclass(frozen=True)
class Tree:
    """Claims, what each delivers, and the goal over them, checked once by `read`."""

    claims: dict[str, Claim]
    """The claims, by name."""
    delivers: dict[str, float]
    """The fulfillment each claim gives the goal if it holds."""
    goal: Goal
    """The goal."""


def read(text: str) -> Tree:
    """Reads and checks a tree.

    Raises:
        ValueError: a bad claim (see `belief.claim`), a delivery outside [0, 1], or a goal naming an unknown claim.
    """
    data = tomllib.loads(text)
    tables = data["claim"]
    claims = {name: claim(name, table) for name, table in tables.items()}
    delivers = {name: float(table["delivers"]) for name, table in tables.items()}
    for name, d in delivers.items():
        if not 0.0 <= d <= 1.0:
            raise ValueError(f"{name}: delivers {d}, outside [0, 1]")
    return Tree(claims, delivers, goal(data["goal"], claims))


def goal(table: dict, claims: dict[str, Claim]) -> Goal:
    """Reads one goal node."""
    rules = [rule for rule in RULES if rule in table]
    if len(rules) != 1:
        raise ValueError("a goal must say exactly one of `all` and `any`")
    rule = rules[0]
    parts: list[Goal | str] = []
    for part in table[rule]:
        if isinstance(part, dict):
            parts.append(goal(part, claims))
        elif part in claims:
            parts.append(part)
        else:
            raise ValueError(f"the goal names {part}, which is not a claim")
    return Goal(rule, tuple(parts), float(table.get("p", -math.inf)))


def formula(g: Goal) -> Formula:
    """The goal as an FPL formula over the claims' expected deliveries."""
    parts = [Var(part) if isinstance(part, str) else formula(part) for part in g.parts]
    match g.rule:
        case "all":
            return And(*parts, p=g.p)
        case "any":
            return Or(*parts, p=g.p)
        case _:
            assert_never(g.rule)


def fulfillment(tree: Tree, deliveries: dict[str, float]) -> float:
    """The goal's fulfillment for the given delivery of each claim."""
    return float(evaluate(formula(tree.goal), deliveries).value)


def expected(tree: Tree) -> dict[str, float]:
    """Each claim's expected delivery: its belief times what it delivers."""
    return {name: belief(c) * tree.delivers[name] for name, c in tree.claims.items()}


def usefulness(tree: Tree, name: str) -> float:
    """How much the claim's holding adds to the goal, the other claims at their expected delivery."""
    base = expected(tree)
    return fulfillment(tree, base | {name: tree.delivers[name]}) - fulfillment(tree, base | {name: 0.0})


def price(tree: Tree, name: str, held_if_true: float, held_if_rival: float) -> float:
    """The price of a test of a claim, from the probabilities that it holds under the claim and under its rival."""
    p = belief(tree.claims[name])
    held = p * held_if_true + (1 - p) * held_if_rival
    if_held = posterior(p, held_if_true / held_if_rival)
    if_failed = posterior(p, (1 - held_if_true) / (1 - held_if_rival))
    movement = held * abs(if_held - p) + (1 - held) * abs(if_failed - p)
    return 1 - usefulness(tree, name) * movement
