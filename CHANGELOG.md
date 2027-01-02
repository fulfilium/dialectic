# Changelog

## Unreleased

- The page is the desk of a project (`docs/desk.md`). Its first page is Today: what is new since the person pressed "I have seen
  these", with the newest micropaper and its picture first, the beliefs that moved most, and the runs that are going.
  Micropapers and Beliefs are lists of their own, with names in the bar at the bottom, and the micropapers have a search.
  - The page of a claim shows each open test at the two places where it could leave the belief. What was said of the claim
    itself stands under "How it is counted".
  - Where a belief under a finding has fallen by five points or more since its words were written, the page signs that finding,
    and the top of the micropaper counts it. A belief that rose has no sign, and its row says what it was. `dialectic context`
    counts the same way.
  - The addresses are `#micropapers/NAME`, `#beliefs/NAME`, `#beliefs/NAME/ID` and `#runs/NAME`. The addresses before, such as
    `#claim.NAME`, open the first page.
  - A sentence says a probability and a worth in whole percents, "63%" where it said "0.63", also in `dialectic context`. The
    tables of the command line and `dialectic json` are as they were.
  - A press of "I have seen these" keeps the heads of the store, so a record that arrives later is new, whatever its date. "Show
    them as new again" takes the last press back.
  - `news::News` is what one reading says that an earlier one did not, `store::below` is the part of a history below some
    heads, and `belief::after` what an outcome would make of a belief, which `worth::OpenTest` holds as `after`. `weighed::Since` has `corrected`, and `Dated::fallen` is in place of
    `Dated::moved`.
  - A program that takes the application passes what its pages post to `Claims::posted`, keeps `Claims::kept` on the device and
    opens with `Claims::open`, and calls `looks.shared` of `app/web/looks.ts`, so that two tabs agree. `Claims::name` is cut
    short for the line over a window, and `Claims::title` is whole. It writes no style for a fold.
- A confidence is never said alone. Beside its word stands the number of settings (the reader's word for a cell) where
  the claim was tested: "high confidence, tested in 1 of 3 settings". A claim made of others says the count of the part
  that gives its word, and an untested claim says "tested in 0 of 3 settings". The page of a claim, `dialectic context` and
  `dialectic show` say it; the last has it in its `confidence` column, which replaces the columns `cells` and `confidence`.
  - `dialectic json` has, under a claim made of others, `weakest_part` with `tested_pools` and `scope_pools`.
    `tested_pools` counts the tested pools of the claim's scope only, so evidence from outside the scope no longer adds
    to it.
  - `weighed::Numbers::confidence` is a `grade::Rated` in place of a `scale::Confidence`. A program that showed it calls
    `words::confidence`, and one that compared or stored the word alone calls `Rated::word`.
- A finding is one thing that we learned from results: a statement, the claims it rests on and a picture. A micropaper is a
  short story of findings, with sections that only tell between them. `dialectic number` and `bars` write a view of
  measurements, `film` names a film that a run made, `finding` a finding, `part` a section that only tells, and `micropaper`
  the story. `dialectic context MICROPAPER` prints it, and `dialectic json` has a list `micropapers` and the films of each
  run. The events are `Quoted`, `Charted`, `Filmed`, `Found`, `Explained` and `Micropaper`, and every store written before
  reads as it did.
  - The page answers a fourth question, what we found. Its first page lists the micropapers, then the claims and tests, then
    the runs that are going. `#micropaper.NAME` is a micropaper and `#run.NAME` a run, and a press on a finding's bar reaches its
    claim in three presses. A test's page links to the runs that test it. A film is the file `things/SHA256` beside the store.
    A program that takes the application gives its desktop the door of `app/web/films.ts`, or no film loads.
  - Where a claim under a finding is believed otherwise than when its words were written, the page and `dialectic context`
    say so beside the finding, with the belief then and now, and at the top how many findings that touches.
  - The page of a run shows the films that the run made.
  - `record::Tree` has `micropapers` and `believed`, `record::Run` has `films`, `context::Node` has a case `Micropaper`,
    `Weighed` has `micropapers`, and `finding::draw` turns a picture into a `Drawing`.
  - Under an open test, the page and `dialectic context` say in one sentence how many runs test it and how they stand, and
    name each run that is still going. `dialectic context` of a piece of evidence says "It is going" on the launch of a run
    that has not ended. `words::open` takes no instant, and `words::told` returns `words::Told`.
- A run ends, and numbers are measured on it. `dialectic end RUN well|failed|lost` writes its end, `dialectic measure RUN`
  a number with its unit and what it was measured on, and `dialectic runs` lists the runs that nobody has ended.
  `dialectic context RUN` prints a run with its measurements and the predictions it tested. The events are `Ended` and
  `Measured`, and every store written before reads as it did, with each of its runs going until somebody writes its end.
  - `dialectic json` has a list `runs`. A run there, and under a piece of evidence, says its state, its tests and its
    measurements. The page and `dialectic context` say of a piece of evidence how its runs ended.
  - `record::Run` has a `state` and `measurements`, `context::Node` has a case `Run`, and `Weighed` has `going`.
  - A record of a run is checked only at the instants of its own run, so a record with an old date is quick to write in a store
    of many runs.
- `docs/findings-and-results.md` designs the measurements, and the views and findings that come after them.
- The page is an application on a desktop of windows: the claims are a list, and a claim opens in a window beside it, as
  far as the screen has room. "Every claim" is the end of the first page.
- `page/app` is the application as a crate, `dialectic-app`, which another program puts on its desktop beside its own.
- The address of a claim is `#claim.NAME` as before. A piece of evidence is now `#claim.NAME/evidence.ID`, and
  `#evidence.ID` opens the first page. So does `#claims`, which the first page now holds. An address that names no place
  opens the first page of the store it names, and says nothing about why.
- The page takes Prosopon 4921149, whose desktop of windows it uses in place of its own.
  - A later address that names another store no longer loads the document again. A window's name is written again when
    its store is read.
  - The address `#/claim.NAME`, with a `/`, opens the claim, as `#claim.NAME` does.
  - `dialectic-app` no longer has `door!`, `Bar` and `Does`: a program's desk implements `tileshost::Desk`, exports
    itself with `tileshost::door!` and shows `tileshost::Bar`. It exports `wanted(base)` beside, by
    `dialectic_app::wanted`.
- The page and `dialectic context` say of an open test what it would make of the belief: "A no would make the belief 23%, and
  a yes 88%", in place of "by about 0.34".
- The numbers and orders of one reading are one value. `Weighed::of(tree)` computes each claim's belief, next cell,
  confidence, usefulness and course, the claims by usefulness, what moved last, the open tests, each proposal's worth and the
  goal's value once,
  and the page and the command line look them up in it. No number changes. On a store of 300 claims in 2,000 objects,
  `dialectic show` takes 0.04 s where it took 1 s, and the page no longer computes at each press.
  - The library's `bounds::beliefs`, `bounds::next_cells`, `belief::latest`, `grade::confidence`, `worth::expected`,
    `worth::usefulness`, `worth::by_usefulness` and `worth::open_tests` are no longer public: read the fields of `Weighed`.
    `plan::plan` takes a `&Weighed`, and `plan::worth` gives way to `Weighed::worths`. `belief::Moved` and `worth::OpenTest` own their evidence, and
    `OpenTest` has a `rival` in place of its `prediction`.
- The page keeps its reading through an address that names no place. After such an address, `#` showed a blank page or
  the instant and the store of the address before it.
- A row is a claim. `Weighed::latest` and `Weighed::tests` hold each claim once, with its steps or its open tests
  (`rows::by_claim`), so `worth::OpenTest` has no `claim`.
  - `dialectic tests` prints each claim once, with its most urgent open test and a column `more` for the others.
    `dialectic tests CLAIM` prints every open test of a claim.
  - `dialectic moved` prints the claims whose belief moved, the last first: from its prior, to where it stands, by how
    many pieces of evidence.
- The page titles a claim by its sentence, and a row says how sure we are, in the IPCC's word with its number. What else
  it says is a sentence of the library's (`words`). A claim's page shows its name once, and copies it for a command.
- `dialectic context NAME [--json]` prints what surrounds a claim, a piece of evidence or a proposal: the way up to the goal,
  what stands beside it, the evidence with its outcomes and writers, the open tests and who launched their runs, and
  the reasons recorded (`context::Node`). A claim's page shows the same value.
  - `Tree` holds the launched runs and the remarks of later records with their reasons. `Evidence::written` and
    `Claim::written` say who wrote a record and when, `Prediction::read` who wrote its outcome, and `Prediction::by`
    and `Prediction::registered` are gone: read `Evidence::written`.
  - `belief::Moved::effect` says whether a piece of evidence moved the belief, and why not where it did not.
- `dialectic json` says who wrote each claim and each piece of evidence, what each predicted, its runs, its remarks and
  what it did to the belief, a proposal's tests and lifts, and the writers not trusted. Every field it had keeps its name
  and its meaning. The evidence of a claim stands the earliest first, where it stood in the order of the names. A measure
  that is whole, such as a cost, is written `1.0`, and the fields stand in the order of their names.
- A claim's page draws its belief over time, beside the seven words (`picture`), with Prosopon's `steps`, and each piece of evidence has a page,
  `#evidence.NAME`: what was predicted, what was run, what came out, who wrote each and when.
- A press on the page shows its place at once. Before, a tap on a claim in the list did nothing until "Show" was pressed on
  a line that said "2 updates". `page/tests/journey.test.ts` goes from the list to a claim, to its evidence and back in a
  browser, and `scripts/check.sh page` runs it.
  - A claim opens at its top. The browser's way back shows a place where it was left, and so does the page's own when it
    leads to a page that was open before, also past other claims. The page needs Chrome 105, Safari 26.2 or Firefox 147, or a later one.
  - The page has the colours, fonts and distances of Prosopon's new look, and a claim's sentence has the whole width under the way back.
  - Prosopon is at `30f9e28`, and Prodrome at `6f27a62` in both workspaces. A store that holds two histories reads as before, and
    a write to it is refused as before. The page's action colour is a clearer blue. A press counts as soon as the page first
    shows its links. Later, the page takes no press for half a second on what has just moved or come, also after a way back,
    so that a press does not land on what was not yet there to read.
  - The page's paragraphs have Prosopon's look, so a claim's "Likely, 0.90" is not bold. The line that says as of when is a
    note about the reading, in the small type.
  - Prosopon's `pageOf` builds the page, which is served with `serve.mjs`, `tokens.css` and `components.css` beside it.
- A reader that closes the pipe, as `dialectic show | head` does, ends the command quietly.
- `scripts/check.sh` runs the checks that CI runs, part by part, and CI runs them by it.

- `dialectic most CLAIM --why TEXT WRITE` marks a claim tested directly as said of most of its scope. The new event
  `Most` leaves every earlier event as it was, so stores already written read as before; the schema's name changes with
  the new event.
  - Each pool of a marked claim is one draw from its scope. Its belief is the probability that the share of the scope in
    which it holds is above one half, given every pool's ratio, and no longer the sum of the pools' log ratios. With no
    evidence it reads its prior, and one pool multiplies its odds by less than 3.
  - Its next cell is the expected share, from the same pools, and no longer the mean of the Beta.
  - The price of a test and a registrant's score use the chance that a marked claim holds in the test's pool.
  - The store refuses a second mark, a mark on a name with no record, on a parent claim, a prediction, a reading or a paper, or
    dated before the claim. An untrusted writer's mark is a claim.
  - `json` adds `"reach": "tested"|"most"` to each claim tested directly. `show` lists the marked claims on a line `said of most
    of their scope: ...`, before the pools.
  - The library's `belief::held`, `belief::next`, `belief::here` and `belief::moved` read a `Leaf` by its `reach`.

- Dialectic takes every Prodrome crate from git at one commit after the release 0.14.0, in place of 0.12.0 from
  crates.io. The crates on the registry hold 0.12.0 and may lag, and a crate from git and the same crate from the
  registry are two crates to the compiler, so none comes from the registry. Prodrome's `Hash` no longer has `as_str`;
  dialectic calls `to_hex`, and `Hash` is `Copy`. A literal is read by move, so `Declared::from_value` takes the value. No stored byte changes: stores already written read as before, and the schema's name is
  the same.

- `dialectic uninformative NAME --why TEXT WRITE` marks a prediction as a test its rival would have passed too, as
  a control that does nothing does when it already meets the line. The new event `Uninformative` leaves every earlier
  event as it was, so stores already written read as before; the schema's name changes with the new event.
  - A marked prediction's ratio is exactly 1 once it is read, whatever its outcome and its tuned or indirect marks, so
    the claim's belief is the belief without its outcome. An open marked prediction is listed among the open tests with a
    movement of 0.
  - Its cell is no tested pool of the claim, and the rating leaves the prediction out.
  - The outcome and the forecast stay: the registrant's Brier score and the base rate are unchanged.
  - The store refuses a second mark, a mark on a name with no record, on a claim, a reading or a paper, or dated before
    the registration. A mark may follow the outcome. An untrusted writer's mark is a claim.
  - `json` adds `"uninformative": true|false` to each entry of a claim's `evidence`. `show` lists the marked predictions
    on a line `uninformative: ...`, after `indirect:` where there is one.
  - `Evidence` has a field `informativeness`, and `belief::tested_log_ratios` leaves out the uninformative.

- `dialectic indirect NAME --why TEXT WRITE` marks a prediction, a reading or a paper as bearing on its claim only
  indirectly: its cell stands in for the thing the claim is about, as a control run does. The new event `Indirect`
  leaves every earlier event as it was, so stores already written read as before.
  - An indirect record's ratio moves one step toward 1 on the coarse scale. The step adds to a tuned mark's and to a
    paper's scope.
  - Its cell is no tested pool of the claim: `tested_pools` in `json` and the `cells` column of `show` count only
    pools with direct evidence, and the Beta of the next-cell generality is found from the direct evidence alone. The
    belief keeps the discounted ratio.
  - GRADE's `indirectness` is added to the claim's downgrades.
  - The store refuses a second mark on a record, a mark on a name with no record, on a claim, or dated before its
    record. A mark may follow the outcome. An untrusted writer's mark is a claim.
  - `json` adds `"indirect": true|false` to each entry of a claim's `evidence`. `show` lists the marked records on a
    line `indirect: ...`, after `withdrawn:` where there is one.
- The library's `belief::movement` takes the steps toward 1 (`Evidence::steps`) where it took a `Tuning`, and
  `belief::tested_log_ratios` gives the pools tested directly. `Evidence` has a field `directness`.
