# AGENTS.md

Dialectic keeps a research project's questions, claims, predictions, papers, experiments and runs as data. It computes
each claim's belief by Bayes' rule against named rivals, its confidence by GRADE's ratings, and its usefulness and the
price of a test with Fulfillment Priority Logic (FPL). The records will live in Prodrome stores. The design is
`docs/design.typ`; read it before changing what a number means. The code is a prototype that reads claims and a goal
from TOML.

## Before you push

- `uv run ruff check .` and `uv run ruff format --check .`
- `uv run ty check`
- `uv run pytest`
- `typst compile docs/design.typ` when the note changed.

Never skip, loosen or delete a test to make it pass. Find the cause.

## Rules for the code

These follow the FPL package's `AGENTS.md`, which is the model for every fulfilium repository.

1. **One evaluator.** Usefulness and prices are computed by the FPL package (`evaluate`), and later by Prodrome's
   evaluator where a price lives in a store. Do not write a power mean, an "or" or a "not" here. Bayes' rule lives
   in `belief.py` and nowhere else.
2. **Variants are plugins.** A rule that turns evidence into a ratio, or a way of composing claims, is a
   named function behind one interface. It is never a flag inside another function.
3. **Closed sets are `Literal`s**, and a `match` over one ends with `case _: assert_never(x)`. Do not use `Enum`,
   and do not use a `bool` or `None` to mean a state.
4. **Check a value once, where it is made, and trust it afterwards.** `read` checks a tree's names, ranges and
   loops; nothing after it checks them again. Records are frozen dataclasses.
5. **Use the type parameter syntax** (`def f[T](...)`, `type Rule = ...`), not `TypeVar` or `Generic`.
6. **Keep it simple.** Inline a one-line helper that has one caller. Do not add a parameter that no caller sets.
   Delete dead code.
7. **Few tests: golden runs and laws.** A test states one law (a run counts once in each direction; the order of
   evidence does not matter; a test the rival passes moves nothing) or guards one bug that nothing else would catch. Loop over the cases inside the
   test, not with `parametrize`, and name the case in the assert message.
8. **Docstrings give the contract; comments say why.** Never write history ("now", "used to") in either.

## Rules for the numbers

These are what the design note argues for. Change one only together with the note.

1. **Belief is a probability; usefulness is a fulfillment.** Never multiply a usefulness like a probability, and never
   compose a belief with a power mean.
2. **A number has a source.** A prior has an author and a reason. A likelihood ratio is registered with its
   prediction before the run, on the coarse scale (1, 2, 5, 20, 100 and their inverses). A belief is computed. An
   override has an author and a reason and is shown beside the computed value.
3. **Every test names its rival.** A test that the rival would pass too has a ratio of 1.
4. **Evidence counts once.** Runs that share data or a seed group are one unit. Evidence from one group of runs
   counts once in each direction.
5. **Report on the established scales.** Belief in the IPCC's likelihood words with its probability, and confidence
   in its five words, computed by GRADE's rules as the note maps them.

## Writing

Write for a reader who does not know the project yet. Use short, plain sentences in the active voice, with a
concrete subject and a plain verb. Define a term the first time you use it. Do not drop "the" and "a", and do not
write slogans or riddles. Documents are Typst; a document that needs a video or an interactive plot may use Typst's
HTML export.

| Do not write | Write |
|---|---|
| failures don't wash out | A failed prediction lowers the belief by its registered ratio, and a failed cell stays a failed trial. |
| scope-aware composition | A run supports a claim only where the run's scope and the claim's scope overlap. |
| belief flows up | A claim's belief is computed from its prior and the likelihood ratios of its evidence. |

A commit has a title that names the change, then a short body that says what was wrong and what changed. It has no
trailers and no session links, and its author and committer use the GitHub noreply address.

The repository is public. Do not write private names, paths, accounts, claims or results in code, tests, documents
or commit messages. Use invented examples, such as a heat pump, a bakery or a greenhouse.
