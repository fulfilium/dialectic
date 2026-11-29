"""A claim tree, read from TOML and composed with Fulfillment Priority Logic.

A tree file has three tables. `evidence` maps a leaf to its surety, a number in [0, 1] that a rule outside this file
computed from runs. `failures` maps a failed prediction to its strength, also in [0, 1]. `claim` holds the claims:
each says `all = [...]` (it holds where every part holds) or `any = [...]` (it holds where one part holds), may set
the mean's exponent `p`, and may name the failed predictions inside its scope in `failed`.

A claim becomes an FPL formula: `And` for `all`, `Or` for `any`, both at p = -inf unless the file says otherwise, so
`all` is the weakest part and `any` the strongest. Each failure is a `Not` joined to the claim by a minimum, so a
failure of strength f caps the claim at 1 - f, however much evidence agrees with it (`docs/design.typ`, question 5).
A part named twice is one input, read once, so evidence that two claims share is not counted twice.
"""

import math
import tomllib
from dataclasses import dataclass
from typing import Literal, assert_never

from fulfillment_priority_logic import And, Formula, Not, Or, Var, evaluate

type Rule = Literal["all", "any"]
"""How a claim's parts compose: `all` holds where every part holds, `any` where one does."""

RULES: tuple[Rule, ...] = ("all", "any")
"""Every rule, in the order a reader looks for them."""


@dataclass(frozen=True)
class Claim:
    """One claim: how its parts compose, the parts, the mean's exponent and the failed predictions it carries."""

    rule: Rule
    """How the parts compose."""
    parts: tuple[str, ...]
    """The names of the claims and evidence it rests on."""
    p: float
    """The exponent of the mean; -inf makes `all` the minimum and `any` the maximum."""
    failed: tuple[str, ...]
    """The failed predictions inside its scope, each a key of the tree's `failures`."""


@dataclass(frozen=True)
class Tree:
    """A checked claim tree: every name it uses is defined, and no claim rests on itself."""

    evidence: dict[str, float]
    """The surety of each evidence leaf."""
    failures: dict[str, float]
    """The strength of each failed prediction."""
    claims: dict[str, Claim]
    """The claims, by name."""


def read(text: str) -> Tree:
    """Reads a tree from TOML text and checks it once.

    Raises:
        ValueError: a number outside [0, 1], a claim with no parts or two rules, an unknown name, or a loop.
    """
    data = tomllib.loads(text)
    evidence = {name: float(x) for name, x in data.get("evidence", {}).items()}
    failures = {name: float(x) for name, x in data.get("failures", {}).items()}
    for name, x in (evidence | failures).items():
        if not 0.0 <= x <= 1.0:
            raise ValueError(f"{name}: {x} is outside [0, 1]")
    if overlap := evidence.keys() & failures.keys():
        raise ValueError(f"{sorted(overlap)} name both evidence and a failure")
    claims = {name: claim(name, table) for name, table in data.get("claim", {}).items()}
    for name, c in claims.items():
        for part in c.parts:
            if part not in evidence and part not in claims:
                raise ValueError(f"{name} rests on {part}, which the tree does not define")
        for failure in c.failed:
            if failure not in failures:
                raise ValueError(f"{name} names the failure {failure}, which the tree does not define")
    tree = Tree(evidence, failures, claims)
    for name in claims:
        formula(tree, name)
    return tree


def claim(name: str, table: dict) -> Claim:
    """Reads one claim's table."""
    rules: list[Rule] = [rule for rule in RULES if rule in table]
    if len(rules) != 1:
        raise ValueError(f"{name} must say exactly one of `all` and `any`")
    rule = rules[0]
    parts = tuple(table[rule])
    if not parts:
        raise ValueError(f"{name} has no parts")
    return Claim(rule, parts, float(table.get("p", -math.inf)), tuple(table.get("failed", ())))


def formula(tree: Tree, name: str, path: tuple[str, ...] = ()) -> Formula:
    """The FPL formula of a claim or an evidence leaf, its parts expanded.

    Raises:
        ValueError: the claim rests on itself, with the loop's path.
    """
    if name in path:
        raise ValueError(f"a loop: {' -> '.join((*path, name))}")
    if name in tree.evidence:
        return Var(name)
    c = tree.claims[name]
    parts = [formula(tree, part, (*path, name)) for part in c.parts]
    match c.rule:
        case "all":
            body: Formula = And(*parts, p=c.p, name=name)
        case "any":
            body = Or(*parts, p=c.p, name=name)
        case _:
            assert_never(c.rule)
    if not c.failed:
        return body
    return And(body, *(Not(Var(failure)) for failure in c.failed), p=-math.inf)


def surety(tree: Tree, name: str) -> float:
    """The surety of a claim: its formula evaluated on the tree's evidence and failures."""
    return float(evaluate(formula(tree, name), tree.evidence | tree.failures).value)
