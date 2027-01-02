# AGENTS.md

Dialectic keeps a research project's claims, predictions, papers and runs as records in a Prodrome store. It computes
each claim's belief by Bayes' rule against named rivals, its confidence by GRADE's ratings, and its usefulness and the
price of a test as terms of Fulfillment Priority Logic (FPL) read by Prodrome's evaluator. The design is
`docs/design.typ`; read it before changing what a number means or what a record holds. The code is Rust: the library
`core/` (crate `dialectic`), the command line `cli/`, and the page `page/`, a workspace of its own so that the command
line does not build a page framework. In it, `page/app/` is the application (crate `dialectic-app`), `page/` is that
application alone on a desktop of windows, and `page/tests/neighbour/` is a program that puts it beside its own. The
library says what a number means, the command line writes and prints, and the page shows.

## Before you push

- Merge `origin/main`, then run `scripts/check.sh`, which runs what CI runs: `nix flake check`, and `nix flake check
  ./page` for the page's format, lints, docs and tests, its build for the browser, and, on Linux, its journeys in one.
  `scripts/check.sh page` runs one part.
- `nix flake check` runs `cargo fmt --check`, `cargo clippy --all-targets -D warnings`, `cargo doc` with
  warnings denied, `cargo test`, `nixpkgs-fmt --check flake.nix`, and compiles the design note.
- Inside `nix develop`, the same commands run one by one: `cargo fmt --all`, `cargo clippy --workspace --all-targets
  -- -D warnings`, `cargo test --workspace`, `typst compile docs/design.typ`.
- `nix run ./page` serves the page. `cargo run --release -p dialectic --example generated -- DIR` writes a store of 300
  claims in 2,000 objects into the new directory DIR, to measure the page and the command line on.

Never skip, loosen or delete a test to make it pass. Find the cause.

## Rules for the code

These follow the FPL package's `AGENTS.md`, which is the model for every fulfilium repository.

1. **One evaluator.** Usefulness and prices are Prodrome terms (`prodrome-term`), read by Prodrome's evaluator
   (`prodrome-fpl`). Do not write a power mean, a minimum of fulfillments or a complement here; build the term. A
   construct Prodrome lacks is asked for there. Bayes' rule lives in `core/src/belief.rs` and nowhere else.
2. **Variants are enums**, matched exhaustively, with no wildcard arm over a closed set. Do not use a `bool` or an
   `Option` to mean a state; `Option` means a value that may be absent.
3. **Check a value once, where it is made, and trust it afterwards.** A tree is made in one place, `reading::tree`,
   from a store's reading at an instant; it checks names, ranges, kinds, references, loops and the goal, and nothing
   after it checks them again. A panic after it names the check that makes it impossible. `store::write` appends a
   record only when every reading from the record's instant on still builds, so the same checks hold where a record
   is written.
4. **Records live in the store, and only commands write them.** Each command appends one event under its writer's
   actor; no file format stands beside the store, and no record has a field for its author. The schema is declared in
   `core/src/schema.rs`, and its name is pinned by a law test: changing an event's fields would leave stores already
   written unreadable, so a new kind of data is a new event, and the old events stay as they are. Prodrome's crates are
   taken from git at one commit.
5. **Typed and functional.** Records are plain structs and enums with public fields; computations are functions of
   them. No trait objects or builders where a function will do.
6. **Keep it simple.** Inline a one-line helper that has one caller. Do not add a parameter that no caller sets.
   Delete dead code. Add a dependency only for what the standard library and Prodrome do not give.
7. **Few tests: golden runs and laws.** A test checks one law (a run counts once in each direction; a ratio of 1
   moves nothing; the parent interval contains every consistent assignment; the likelihood words partition [0, 1]) or
   guards one bug that nothing else would catch. Loop over the cases inside the test and name the case in the assert
   message. `cli/tests/golden.rs` runs the worked example, `examples/heat_pump.console`, a script of commands with
   explicit instants and the outputs they print, against a scratch store. When an output is meant to change, write
   the new output into the script in the same commit as the change, and the design note's numbers with it.
8. **In docs we give the contract; in comments we say why.** Put a doc comment on every public item. Never write history ("now",
   "used to") in either.

## Rules for the numbers

The design note gives the reasons for these. Change one only together with the note.

1. **Belief is a probability; usefulness is a fulfillment.** Never multiply a usefulness like a probability, and never
   compose a belief with a power mean.
2. **A number has a source.** A prior has an author and a reason. A likelihood ratio comes from the two probabilities
   a prediction registered before its run, rounded to the coarse scale (1, 2, 5, 20, 100 and their inverses), or is
   typed on that scale. An exact ratio is computed by the tool from runs read one by one, never typed.
3. **Every test names its rival.** A test that the rival would pass too has a ratio of 1.
4. **Evidence counts once.** Runs that share data or a seed group are one unit. Evidence from one group of runs
   counts once in each direction.
5. **Report on the established scales.** Belief in the IPCC's seven core likelihood words with its probability, and
   confidence in its five words, computed by GRADE's rules as the note maps them. Report a parent as the Fréchet
   interval, and give a point only where its parts' correlation is marked.
6. **No back-filling.** A prediction registered without probabilities is recalled with its outcome and its coarse
   ratio; its probabilities are never written after the outcome, and the store refuses a second outcome.
7. **Belief is computed in the reading, never stored.** A number written only because other events were written goes
   stale. Where another store needs a claim's price, write an assessment that rests on the evidence it read and names
   the tool's version (the design note's "Records in a store").
8. **One reading is one value.** `Weighed::of` computes the numbers and orders of a tree's claims, open tests, proposals
   and goal once (`core/src/weighed.rs`), and the page and the command line look them up there. A number or an order that
   is a function of the whole tree is a field of that value; the plan's order also depends on the reader's discount.

## Rules for the page

`page/` is a Prosopon application, the desk of a research project, that shows a store in a browser (`docs/desk.md`). These
rules keep it small enough that one reader can hold it whole. A change that needs one of them bent is a change of the
rule, and the maintainer makes it.

1. **One minute.** Somebody who opens the page after three days away knows in one minute what was found, what is asked of
   them, and what runs. From there each press answers what we believe, why, and what would change it. A view that answers
   none of these is not added, and nothing is said twice: each thing has one home, and every other page names it.
2. **The page computes nothing.** Every number, word and order comes from `core/`. What the page needs and the library
   lacks goes into the library with its law, where the command line can print it too.
3. **The address says every window.** The store, the instant, the writers not trusted and the things that are open are in it,
   so a link shows every reader the same things. The device keeps one thing beside it: the looks, which are the presses of
   "I have seen these", each with the heads of the store as it was read, and the presses that were taken back. It is a set
   that only grows and is joined by union, and opening a page never adds to it. The page writes no record: a record is written by a command.
4. **Seven at most.** A list shows its first seven, or three where it stands among others, and folds the rest, in an order
   that puts what matters first. The list of beliefs is the one full list, so that the browser's own search finds a claim by
   its words, and it has no filter. The list of micropapers has a search, because one is looked for by words that its title
   does not hold. A list that is empty draws nothing, no heading and no name in the bar.
5. **One form for a number.** A probability and a fulfillment are whole percents (`words::chance`). A confidence always
   stands beside the count of settings where its claim was tested (`words::confidence`).
6. **Parts come from Prosopon's catalogue.** The page draws no part of its own and says no colour or size that is not a
   token. A part that is missing is proposed there.
7. **No project in it.** It opens any dialectic store, and its example is the heat pump. A project brings content and no
   code. What the record does not hold and one project has (its machines, a plan of its own) is an application of that
   project, which links here or takes this application onto its desktop.
8. **It stays small.** What is not about this page moves into the library or into Prosopon.

## Writing

Write for a reader who does not know the project yet. Use short, plain sentences in the active voice, with a
concrete subject and a plain verb. Define a term the first time you use it. Do not drop "the" and "a", and do not
write slogans or riddles. Documents are Typst; a document with a video or an interactive plot may use Typst's
HTML export.

| Do not write | Write |
|---|---|
| failures don't wash out | Dialectic lowers the belief by the registered ratio of a failed prediction, and a failed cell stays a failed trial. |
| scope-aware composition | A run supports a claim only where the run's scope and the claim's scope overlap. |
| belief flows up | A claim's belief is computed from its prior and the likelihood ratios of its evidence. |

A thing does not do a thing. A person, "we", a model or a running program acts. A project, a document, a plan, a file or
an idea does not write, decide, promise, keep, say, want, know or learn; a text may describe, list, name, show or hold
what is in it. A running program is an actor ("the server refuses the write" is right). Use "we" for what the authors
do and "you" for what the reader does, and use a passive only where the actor does not matter.

- Wrong: "A research project writes down its claims."
- Right: "In a research project, we write down the claims."

A commit has a title that names the change, then a short body that describes what was wrong and what changed. It has no
trailers and no session links, and its author and committer use the GitHub noreply address.

The repository is public. Do not write private names, paths, accounts, claims or results in code, tests, documents
or commit messages. Use invented examples, such as a heat pump, a bakery or a greenhouse.
