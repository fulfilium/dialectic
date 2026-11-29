# AGENTS.md

Dialectic keeps a research project's claims, predictions, papers and runs as data. It computes each claim's belief by
Bayes' rule against named rivals, its confidence by GRADE's ratings, and its usefulness and the price of a test as
terms of Fulfillment Priority Logic (FPL) read by Prodrome's evaluator. The design is `docs/design.typ`; read it
before changing what a number means. The code is Rust: the library `core/` (crate `dialectic`) and the command line
`cli/`.

## Before you push

- `nix flake check`, which runs `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo doc` with
  warnings denied, `cargo test`, `nixpkgs-fmt --check flake.nix`, and compiles the design note.
- Inside `nix develop`, the same commands run one by one: `cargo fmt --all`, `cargo clippy --workspace --all-targets
  -- -D warnings`, `cargo test --workspace`, `typst compile docs/design.typ`.

Never skip, loosen or delete a test to make it pass. Find the cause.

## Rules for the code

These follow the FPL package's `AGENTS.md`, which is the model for every fulfilium repository.

1. **One evaluator.** Usefulness and prices are Prodrome terms (`prodrome-term`), read by Prodrome's evaluator
   (`prodrome-fpl`). Do not write a power mean, a minimum of fulfillments or a complement here; build the term. A
   construct Prodrome lacks is asked for there. Bayes' rule lives in `core/src/belief.rs` and nowhere else.
2. **Variants are enums**, matched exhaustively, with no wildcard arm over a closed set. Do not use a `bool` or an
   `Option` to mean a state; `Option` means a value that may be absent.
3. **Check a value once, where it is made, and trust it afterwards.** `read` checks a tree's names, ranges, kinds and
   loops, and builds the goal term; nothing after it checks them again. A panic after `read` names the check that
   makes it impossible.
4. **Typed and functional.** Records are plain structs and enums with public fields; computations are functions of
   them. No trait objects or builders where a function will do.
5. **Keep it simple.** Inline a one-line helper that has one caller. Do not add a parameter that no caller sets.
   Delete dead code. Add a dependency only for what the standard library and Prodrome do not give.
6. **Few tests: golden runs and laws.** A test states one law (a run counts once in each direction; a ratio of 1
   moves nothing; the parent interval contains every consistent assignment; the likelihood words partition [0, 1]) or
   guards one bug that nothing else would catch. Loop over the cases inside the test and name the case in the assert
   message. `cli/tests/golden.rs` runs the worked example; when an output is meant to change, write the new output to
   `examples/heat_pump.out` in the same commit as the change, and the design note's numbers with it.
7. **Docs give the contract; comments say why.** Put a doc comment on every public item. Never write history ("now",
   "used to") in either.

## Rules for the numbers

These are what the design note argues for. Change one only together with the note.

1. **Belief is a probability; usefulness is a fulfillment.** Never multiply a usefulness like a probability, and never
   compose a belief with a power mean.
2. **A number has a source.** A prior has an author and a reason. A likelihood ratio comes from the two probabilities
   a prediction registered before its run, rounded to the coarse scale (1, 2, 5, 20, 100 and their inverses), or is
   typed on that scale. An exact ratio is computed by the tool from runs read one by one, never typed.
3. **Every test names its rival.** A test that the rival would pass too has a ratio of 1.
4. **Evidence counts once.** Runs that share data or a seed group are one unit. Evidence from one group of runs
   counts once in each direction.
5. **Report on the established scales.** Belief in the IPCC's seven core likelihood words with its probability, and
   confidence in its five words, computed by GRADE's rules as the note maps them. A parent reports the Fréchet
   interval, and a point only where its parts' correlation is marked.
6. **No back-filling.** A prediction registered without probabilities keeps its coarse ratio; its probabilities are
   never written after the outcome.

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
