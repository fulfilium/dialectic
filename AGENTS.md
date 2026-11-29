# AGENTS.md

Dialectic keeps a research project's questions, claims, predictions, experiments and runs as data, and composes
them into a surety for each claim with Fulfillment Priority Logic (FPL). The records will live in Prodrome stores.
The design is `docs/design.typ`; read it before changing what a number means. The code is a prototype that reads a
claim tree from TOML.

## Before you push

- `uv run ruff check .` and `uv run ruff format --check .`
- `uv run ty check`
- `uv run pytest`
- `typst compile docs/design.typ` when the note changed.

Never skip, loosen or delete a test to make it pass. Find the cause.

## Rules for the code

These follow the FPL package's `AGENTS.md`, which is the model for every fulfilium repository.

1. **One evaluator.** Every surety is computed by the FPL package (`evaluate`, `math.p_mean`), and later by
   Prodrome's evaluator where a price lives in a store. Do not write a power mean, an "or" or a "not" here.
2. **Variants are plugins.** A rule that turns evidence into a surety, or a semantics for composing claims, is a
   named function behind one interface. It is never a flag inside another function.
3. **Closed sets are `Literal`s**, and a `match` over one ends with `case _: assert_never(x)`. Do not use `Enum`,
   and do not use a `bool` or `None` to mean a state.
4. **Check a value once, where it is made, and trust it afterwards.** `read` checks a tree's names, ranges and
   loops; nothing after it checks them again. Records are frozen dataclasses.
5. **Use the type parameter syntax** (`def f[T](...)`, `type Rule = ...`), not `TypeVar` or `Generic`.
6. **Keep it simple.** Inline a one-line helper that has one caller. Do not add a parameter that no caller sets.
   Delete dead code.
7. **Few tests: golden runs and laws.** A test states one law (a failure caps its claim; a shared run counts once;
   the surety stays in [0, 1]) or guards one bug that nothing else would catch. Loop over the cases inside the
   test, not with `parametrize`, and name the case in the assert message.
8. **Docstrings give the contract; comments say why.** Never write history ("now", "used to") in either.

## Rules for the numbers

These are what the design note argues for. Change one only together with the note.

1. **A number has a source.** A leaf's surety comes from its evidence by a named, versioned rule. An interior
   surety comes from composition. A person may override either, as a bound with a written reason, and the computed
   value stays visible beside it. Nobody types a bare number into a tree.
2. **Evidence counts once.** A leaf is a run or a population of runs, named by its hash. Runs that share data or
   a seed group are one unit of evidence, however many learners or plots they hold.
3. **A failure is a "not".** A failed prediction caps the claim it bears on within the prediction's scope. It is
   never one more sample in an average.
4. **A part outside a claim's scope reads as no value; a part inside it that nothing tested does not.** An untested
   part inside the scope reads as the rule's value for untested ground, which is low.
5. **Probabilities are for forecasts.** A registered prediction may carry the probability that it holds. A claim's
   surety is a degree of establishment and is not multiplied like a probability. (This is the note's
   recommendation, not yet a decision.)

## Writing

Write for a reader who does not know the project yet. Use short, plain sentences in the active voice, with a
concrete subject and a plain verb. Define a term the first time you use it. Do not drop "the" and "a", and do not
write slogans or riddles. Documents are Typst; a document that needs a video or an interactive plot may use Typst's
HTML export.

| Do not write | Write |
|---|---|
| failures don't wash out | A failed prediction caps its claim, however many runs agreed with it. |
| scope-aware composition | A run supports a claim only where the run's scope and the claim's scope overlap. |
| surety flows up | A claim's surety is computed from the sureties of the claims and the evidence it rests on. |

A commit has a title that names the change, then a short body that says what was wrong and what changed. It has no
trailers and no session links, and its author and committer use the GitHub noreply address.

The repository is public. Do not write private names, paths, accounts, claims or results in code, tests, documents
or commit messages. Use invented examples, such as a heat pump, a bakery or a greenhouse.
