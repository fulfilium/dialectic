# dialectic

Dialectic is a tool for keeping science as data. In a research project, we write down the claims, the predictions we
register before each experiment, and the runs and papers that bear on them. From these records dialectic computes four
things for each claim: a *belief* (the probability that the claim is true where it was tested), a *generality* (the
probability that it holds in a new *setting* of its scope: another climate, task, system or kind of house, which the
records and commands call a *cell*), a *confidence* (how much evidence, and how good, stands behind the belief), and a
*usefulness* (how much the claim matters to the project's goal). It then prices each open test by how much it could
teach about what matters.

Belief and confidence follow practice that large communities already use. When we register a prediction, we name
the rival explanation it tests against, as in Heuer's Analysis of Competing Hypotheses, and state before the run how
likely it is to hold under the claim and under the rival. The outcome updates the belief by Bayes' rule in log-odds, with the
ratio rounded to a coarse scale (1, 2, 5, 20, 100). A test that the rival would pass too moves nothing, and evidence
read from the same runs counts once in each direction. Beliefs are reported in the IPCC's likelihood words, and
confidence is GRADE's certainty rating in the IPCC's confidence words. Dialectic reports a claim made of other
claims as the Fréchet interval, which holds whatever their correlation. Each stated prediction is a forecast, scored by Brier's
rule against the project's base rate.

Usefulness and prices are terms of [Fulfillment Priority Logic](https://github.com/fulfilium/fulfillment-priority-logic)
(FPL), a language of power means for turning several requirements, each met to a degree in [0, 1], into one score.
Dialectic builds them with the term crates of [Prodrome](https://github.com/fulfilium/prodrome) and reads them with
Prodrome's evaluator.

The records live in a Prodrome store from the first one written. A store only adds objects, each named by the hash of
its bytes and resting on what its writer held, so it shows what a file cannot: that a prediction's probabilities were
written before its outcome, that its outcome was written once, and that it was registered before its run. Each record
is written by one command, under its writer's own actor name, and every number dialectic reports is computed from a
reading of the store at an instant. The design, its worked example and its sources are in
[`docs/design.typ`](docs/design.typ).

## Use

`dialectic init DIR` begins a store. Then each command appends one record, dated `--at` (the clock when absent) and
written by `--actor`: `claim`, `compose` (a claim made of others), `predict`, `recall` (a prediction registered before
probabilities were asked for, with its outcome), `outcome`, `count` (an outcome read run by run), `observe` (a result
read without a registered line), `paper`, `lineage` (groups of runs made one after another on one question, which count
as one group), `pool` (cells that are samples of one system under one learner configuration, which count as one
cell), `tuned` (a mark on a prediction registered after its method was tuned on its cell, which moves its ratio
one step toward 1), `indirect` (a mark on a prediction, a reading or a paper whose cell only stands in for the claim's,
as a control does: it moves the record's ratio one step toward 1, leaves its cell out of the claim's tested pools and
its next-cell generality, and adds GRADE's `indirectness`), `uninformative` (a mark on a prediction whose rival would have met its line too, as a control that does nothing does: its ratio becomes exactly 1, its cell leaves the claim's tested pools, and the rating leaves it out; the outcome stays, and its registrant's forecast is still scored; in the worked example, a claim that a held test had raised from 0.4 to 0.571 reads 0.4 again), `most` (a mark on a claim that says it holds in most of its scope: each pool is then one draw, so a failure stays one
however many pools held, and the belief is the probability that it holds in more than half; its next cell is the expected
share), `void` (a prediction whose test will never be read, because its runs were invalidated or never
made: it moves nothing, is not scored and leaves the open tests; a prediction that was read cannot be withdrawn),
`run`, `end` (a run ended well, it failed, or it was lost and nobody saw it end), `measure` (a number measured on a run, with its unit and what it was measured on; a corrected one replaces the first, which stays in the store), `film` (a film that a run made, by the SHA-256 of its bytes), `number`, `bars`, `finding`, `part` and `micropaper` (what we found, below), `goal`, `serve`, `propose`, `done` and `drop` (the last four below). A record that a reading of the store would refuse is not
written: an unknown claim, a rival the claim does not name, a probability out of range, a second outcome. `dialectic`
alone prints every command's flags.

```console
$ dialectic init heat-pump
$ dialectic claim saves_energy --store heat-pump --actor lead --at 2026-09-01T09:00:00 \
    --says "the learned controller uses less energy than the stock thermostat at equal comfort" \
    --prior 0.3 --why "the one study found was in another climate" \
    --cell mild --cell cold --cell hot --rival "the savings come from a lower set point" --delivers 0.8
$ dialectic predict A --store heat-pump --actor lead --at 2026-09-02T10:00:00 \
    --claim saves_energy --cell mild --group mild-runs --seeds 4 \
    --rival "the savings come from a lower set point" --held-if-claim 0.8 --held-if-rival 0.3
$ dialectic outcome A held --store heat-pump --actor lead --at 2026-09-10T09:00:00
```

[`examples/heat_pump.console`](examples/heat_pump.console) is the worked example: a script of these commands with the
outputs they print, which the golden test runs against a scratch store. Partway through, `show` reads:

```console
$ dialectic show --store heat-pump
read at 2026-09-16T09:00:00, trusting every writer
claim                belief           likelihood              new setting      confidence                                                 usefulness  grade
few_real_days        0.429            about as likely as not  0.543            very low confidence, tested in 1 of 1 setting              0.400       low -imprecision
saves_energy         0.632            about as likely as not  0.411            medium confidence, tested in 1 of 3 settings               0.300       high -indirectness
trains_in_an_hour    0.400            about as likely as not  0.400            very low confidence, tested in 0 of 1 setting              0.300       low -imprecision
worth_it             [0.000, 0.400]   -                       [0.000, 0.400]   very low confidence, from a part tested in 0 of 1 setting  0.000       all of saves_energy, trains_in_an_hour, few_real_days, unmarked
goal: Least(terms=(Ref(todo='saves_energy'), Ref(todo='trains_in_an_hour'), Ref(todo='few_real_days')))
goal at the expected deliveries: 0.300
```

The energy claim started at 0.3. Dialectic raises it to 0.632 on a registered prediction against a rival (a lower set
point) and a study from another climate, and leaves it where it was on a second prediction that the rival would also
pass. Its generality is lower than its belief, because only one of its three climates was tested. A parent's chance in a
new setting is its rule over its parts' chances, so a parent stated generally is not established by a part that held in
one setting. A confidence is never written alone: beside its word stands the number of settings where the claim was
tested, as in "medium confidence, tested in 1 of 3 settings". Cells declared one pool count once. Four seeds in one
setting show that a result was not luck, and not that it holds in another setting. A claim made of other claims takes
the lowest confidence of its parts, and the count of the part that gives it: "low confidence, from a part tested in 1 of
1 setting". `dialectic tests` lists the claims with an open prediction, each with its most urgent one, and `dialectic
tests CLAIM` every open prediction on a claim. `dialectic moved` lists the claims whose belief moved, the last first,
from the prior of each to where it stands. `dialectic score` prints each registrant's Brier score beside the base
rate's. Each reading takes `--at`, so `show --at 2026-09-11` says what was believed before the study was cited, and
`--untrusted assistant` reads an agent's results as claims and prints the reading that trusts every writer where the two
differ.

`dialectic why CLAIM --store DIR` prints how a belief came about: the prior, then each piece of evidence in the order of
its dates with the belief after it.

`dialectic runs --store DIR` lists the runs that are going, which are those launched and not ended, the longest first, with
what each tests. `dialectic context RUN` prints how a run ended, what was measured on it, and the predictions it tested with
their claims. [`docs/findings-and-results.md`](docs/findings-and-results.md) says what these records mean, and how many runs
a store can hold.

A *finding* is one thing that we learned from results: a statement, the claims it rests on, and the picture that shows it.
A *micropaper* is a short story that the page shows: a question, findings in an order that makes sense, sections that only
tell (how it was done, what we do not know yet), and the work it builds on. Its numbers are measurements of the store, drawn
as a number in a sentence or as bars, so nobody types them. Each write prints the name of its object, and a later write
names it: `number` and `bars` write a view, `finding` and `part` name views, and `micropaper` names findings and sections.

```console
$ bars=$(dialectic bars less_energy --store heat-pump --actor lead --name "energy against the stock thermostat" \
    --bar thermostat=stock-mild --bar learned=mild-1)
$ saves=$(dialectic finding less_energy --store heat-pump --actor lead --picture $bars --claim saves_energy \
    --says "It used 0.86 of the thermostat's energy on seven mild test days.")
$ dialectic micropaper controller_saves --store heat-pump --actor lead --title "The controller saves a seventh" \
    --asks "Can a learned controller use less energy?" --section $saves
```

`dialectic context MICROPAPER` prints it as the page shows it. Beside each finding it says when evidence newer than its
words has come out, and when a claim under it is no longer believed as it was when the words were written, with the belief
then and now. At the top it says how many findings rest on a claim that has fallen.

`dialectic json --store DIR` prints the same reading as one JSON object, for a program: each claim's statement,
belief and next cell (low, high and point), confidence, usefulness, and its evidence with outcomes and writers. The
counts beside a confidence are `tested_pools` and `scope_pools`, which a claim made of others holds under
`weakest_part`, because they are those of one part. In
`dialectic context NAME --json` a claim, a piece of evidence, a proposal and a run have the same fields as there. A program reads
this, never the table that `show` lays out for a person.

## The page

`page/` is the desk of a project: it shows a store in a browser, so that somebody who was away for three days knows in one
minute what was found and what runs. It is a [Prosopon](https://github.com/fulfilium/prosopon) application on a desktop of
windows: a page opens beside the one that it was opened from, as far as the screen has room. Every number on it is one the
library computes, and a press on it opens what it rests on. `nix run ./page` serves it with the worked example's store. It
needs Chrome 105, Safari 26.2 or Firefox 147, or a later one.

![Three pages on a phone. The first, "New to you", since 9 November: the micropaper "The controller saves a seventh" with what it found and its bars, and another that is new, which says that a belief under it has fallen from 99% to 85%. The second is that other micropaper: at the top it counts one finding of two, and at that finding the belief stands at 85% with a circle at 99%, where it was. The third is a belief in its window: how sure we are, its line over time, and the first of what it rests on.](docs/the-page.png)

A project that has only a store writes no code for it. This puts its desk, with the films of the directory `things` beside
the store, into the directory `site`:

```console
$ nix run "github:fulfilium/dialectic?dir=page#carry" -- my-project/store site
```

- `#` is Today: what is new, the newest micropaper with its picture first, then the beliefs that moved most, and what runs.
  "New" means since you pressed "I have seen these", which this device keeps and which you can take back. A record that
  arrives later is new, whatever its date.
- `#micropapers` is every micropaper, with a search, and `#micropapers/NAME` is one: its question, each finding with its
  picture and the beliefs under it, and the tests that are still open on them. Where a belief has fallen since the words
  were written, a sign stands at that finding. A film is the file `things/SHA256` beside the store. Where the file is not
  there, the page says in its place what the film shows and which file it is.
- `#beliefs` is every claim: those that moved since you looked, then the most useful first. `#beliefs/NAME` is one: how sure we
  are, its line over time, what it rests on, and what would change it, with the number after a no and after a yes. A claim is
  titled by its sentence, and its own page shows the name that a command takes and copies it.
- `#beliefs/NAME/ID` is a piece of its evidence, and `#runs/NAME` is a run: its command, whether it is going or how it ended,
  what was measured on it, the films it made and what it tested.
- After a `?`, `store=` names another store (a URL, or `gh:owner/repo@rev/dir` for one on GitHub), `at=` an instant, and
  `without=` a writer whose results are read as claims only. The windows follow after a `~`, so a link shows everyone the
  same things.

[`docs/desk.md`](docs/desk.md) says what each page is a function of, and what comes next: experiments, goals, and questions to
a person.

### The claims beside your own pages

`page/app` is the application without a page: the crate `dialectic-app`. Another Prosopon program puts it on its desktop
beside its own pages with `#[derive(tileshost::Applications)]`, and a link of its own text opens a claim in a window of its
own. `page/tests/neighbour` is such a program, invented, and the shortest account of what one writes: a case in the enum
and a `tileshost::Desk` that calls `dialectic_app::Claims` in Rust (`src/lib.rs`), and `web/main.ts`. The desktop in the
browser is Prosopon's (`desktop.mount`), and the fetching of a store is `page/app/web/stores.ts`.

`nix run ./page#carry -- STORE OUT` writes the page with the store inside it. Use it for a host that
serves a few files, and for a store of many objects: a store beside the page is one request for each object, and a page
that carries its store makes none. It copies the films of the directory `things` beside STORE.

`AGENTS.md` holds the eight rules that keep the page small.

## Goal edges and the plan

The goal names a few top claims, so a mechanism claim learned along the way has a usefulness of 0. `dialectic serve
CHILD --to PARENT --weight W` says that the child is relevant to the parent, with a weight in (0, 1] (a parent's
weights sum to at most 1; loops are refused). A claim's usefulness is its direct usefulness (the goal with the claim
held at 1, less the goal with it at 0) plus, for each edge it serves, the weight times the parent's usefulness, at most
1. `serve` changes no belief, no delivery and not the goal's value, and no claim's usefulness but the child's;
`compose` alone carries belief, and the design note says why the two graphs are kept apart.

`dialectic propose NAME --says TEXT --cost HOURS [--test CLAIM:P_HELD_IF_CLAIM:P_HELD_IF_RIVAL...]
[--adopt CLAIM:P_HELD_IF_CLAIM:P_HELD_IF_RIVAL...] [--delivers CLAIM:DELTA...] [--requires PROPOSAL...] [--works P]`
writes an action not yet taken, with its cost in hours of the scarce resource. `dialectic plan --store DIR [--discount
G]` ranks the open proposals that can start by the Gittins index of the best chain beginning at each: value per cost,
where value is the chance of working times what the tests would teach (usefulness times expected movement of belief,
from the registered probabilities), plus what adopting the methods it tests would add (usefulness times P(claim) times
P(held | claim), for an `--adopt` test, where the method is kept only if its line holds), plus what the proposal would
deliver. Proposals that wait on others follow. `done NAME` and `drop NAME --why TEXT` end a proposal.

`dialectic context NAME --store DIR [--json]` prints what a person needs to take up a claim, a piece of evidence, a
proposal or a run. Of a claim it prints the way up to the goal, the claims that stand beside it, the evidence beneath it with its outcomes and
who wrote each, the open predictions and who launched their runs, and the reasons recorded. The page of a claim shows
the same, with a picture of its belief over time, and each piece of evidence has a page of its own.

## Build

`nix develop` gives the Rust toolchain and Typst, `nix build` builds the command line, and `nix flake check` runs the
tests (the worked example among them), the format and lint checks, and compiles the design note. Without Nix, `cargo
test` and `cargo run -p dialectic-cli -- show --store DIR` work with a recent stable Rust.

The library is `core/` (the crate `dialectic`) and the command line is `cli/`. Dialectic depends on Prodrome's crates
at one commit after its release 0.14.0, taken from git. Dialectic is released under the MIT licence.
