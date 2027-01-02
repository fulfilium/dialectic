// The design of dialectic: belief by established practice, usefulness and urgency by FPL. A note for review.
#set document(title: "Belief and usefulness")
#set page(margin: 2.2cm, numbering: "1")
#set text(size: 10.5pt)
#set par(justify: true)
#show heading.where(level: 1): set block(above: 1.6em, below: 0.8em)
#show table: set text(size: 9.5pt)

#let tbl(..args) = table(stroke: 0.4pt + gray, inset: 5pt, ..args)

#align(center)[
  #text(size: 17pt, weight: "bold")[Belief and usefulness] \
  #text(fill: gray)[The design of dialectic: a note for review, 2026-11-28]
]

= What this note is for

A research project has questions, claims that would answer them, predictions registered before experiments,
and the runs that test them. Dialectic keeps them as records and computes three things from them:

- *belief*: the probability that a claim is true within its scope;
- *confidence*: how much evidence, and how good, stands behind that belief;
- *usefulness and urgency*: how much a claim matters to a question, and which experiment is most worth running next.

The main proposal is that belief and confidence follow practice that large communities already use and have kept
consistent for years, adapted and not invented: the IPCC's calibrated language, GRADE's certainty ratings, the Analysis
of Competing Hypotheses, Bayes' rule in log-odds, and scored forecasting. Usefulness and urgency are what Fulfillment
Priority Logic (FPL) models well: a goal composed of requirements, each met to a degree. Later we compare a
reading in which FPL also composes belief, and say where FPL still fits on the belief side.

Every number in the examples is computed. The examples are invented.

== The running example

A team asks: _can a controller for a home heat pump be learned that keeps the home as warm as the stock thermostat and
uses less energy?_ The stock thermostat is the *control*. The team works in two *realms*. Realm 1 is one real house:
it cannot be controlled, and every day is one sample, so samples bind. Realm 2 is many simulated houses, where anything
can be set, so wall clock binds. Each claim is about one *metric* against the control, and metrics are never added:
samples (days of experience), wall clock (hours of computing), tokens (an agent's cost of writing the controller's
specification) and quality (comfort and energy).

= The kinds of record

#tbl(
  columns: (auto, 1fr),
  [*Kind*], [*What it holds*],
  [Question], [What the team wants to know, its scope, its goal tree over claims (an FPL formula), and a usefulness
    that people set.],
  [Claim], [A statement; its scope (the *cells* where it is meant to hold: a climate, a house type, a realm); a prior
    with who set it and why; its rival explanations; its evidence.],
  [Prediction], [A line written before a run: what will be measured, what result counts as held, the claims it bears
    on, the rival each one is tested against, and two probabilities: that it holds if the claim is true, and that it
    holds if the rival is. Its outcome is written once.],
  [Paper], [Evidence from outside the project: what it found, in which cells, and how far those cells are from the
    claim's.],
  [Experiment], [A document (Typst) in which we register predictions, name the runs and report what was read.],
  [Run], [One launch: command, commit, machine, *seed group* (the runs that move together, such as learners sharing
    data), the experiment, and the SHA-256 of each output. Outputs live outside the store, named by hash.],
  [Lineage], [Groups of runs made one after another on one question, each informed by the last, which count as one
    unit of evidence.],
  [Pool], [Cells that are samples of one system under one learner configuration, such as members drawn from one
    generator, which count as one cell.],
  [Goal edge], [A claim that serves another with a weight, so that the goal reaches claims it does not name. It changes
    usefulness and never belief.],
  [Proposal], [An action not yet taken: its cost in hours of the scarce resource, the tests it would run, what it
    would deliver, what it needs first and its chance of working. It is open until it is done or dropped.],
)

Every kind is kept in a Prodrome store from the first record, and each record is written by one command. The section
"Records in a store" describes how. Today the store holds the question's goal, claims, predictions, readings, papers, lineages, pools, goal edges, proposals and
runs (a run with its group, the predictions it tests, its command, its end and what was measured on it); experiments,
commits, machines and outputs are not records yet. `docs/findings-and-results.md` designs the last of these. Content is Typst, and because the team and its agents write it, a document may use Typst's HTML
export: a run's video beside the number it backs, or an interactive plot.

= Belief and confidence: the practice this adapts

== Two scales, kept apart (IPCC)

The IPCC's guidance for its fifth assessment (Mastrandrea et al., 2010) describes two scales that its authors never merge.
*Likelihood* is a probability, reported in fixed words: _virtually certain_ 99--100%, _very likely_ 90--100%,
_likely_ 66--100%, _about as likely as not_ 33--66%, _unlikely_ 0--33%, _very unlikely_ 0--10%, _exceptionally
unlikely_ 0--1% (and, in limited circumstances, _extremely likely_ 95--100%, _more likely than not_ over 50%,
_extremely unlikely_ 0--5%). *Confidence* is qualitative, one of _very low_, _low_, _medium_, _high_ and _very high_,
and it is a synthesis of the amount of evidence (_limited_, _medium_, _robust_) and the agreement within it (_low_, _medium_,
_high_). Dialectic reports a claim the same way: a belief in the likelihood words, with its probability, and a
confidence beside it. It uses the seven core terms only, each read as the narrowest that applies, so that they
partition [0, 1]: _virtually certain_ from 0.99, _very likely_ from 0.90, _likely_ from 0.66, _about as likely as not_
from 0.33, _unlikely_ from 0.10, _very unlikely_ from 0.01, and _exceptionally unlikely_ below.

== Belief: Bayes in log-odds against named rivals (ACH)

In the Analysis of Competing Hypotheses (Heuer, 1999, chapter 8), the analyst lists every reasonable hypothesis, puts the evidence
down the side of a matrix, and asks of each cell how consistent the evidence is with each hypothesis. Evidence that is
consistent with every hypothesis has no _diagnostic value_ and is deleted. The analyst tries to disprove hypotheses,
because "the most probable hypothesis is usually the one with the least evidence against it, not the one with the most
evidence for it". Heuer suggests refining the matrix with numbers, by asking: "If this hypothesis is true, what is the
probability that I would be seeing this item of evidence?"

Those numbers are likelihoods, so the matrix is Bayes' rule. Dialectic writes it in log-odds:

$ log "odds"(H | E_1, ..., E_n) = log "odds"(H) + sum_i log (P(E_i | H) / P(E_i | R_i)) $

where $R_i$ is the rival named for that evidence. A claim's prior is recorded with who set it and why. When we register a prediction,
we name its rival and state, before the run, the probability that it holds under the claim and under the rival. That
answers the worry that a probability with no model is empty: the model is the rival, written down before the outcome.
A test that the rival also passes has a likelihood ratio near 1 and moves nothing, which is ACH's deletion of
non-diagnostic evidence. A paper is evidence like a run, with an indirectness discount: when its scope differs from
the claim's, its ratio moves one step of the scale toward 1 for a near scope (another climate) and two for a far one
(another domain).

Ratios are written on a coarse scale, against false precision: 1 (no diagnostic value), 2, 5, 20 and 100, and their
inverses. A ratio typed by hand must be one of these. A ratio computed from a prediction's two registered
probabilities is rounded to the nearest step in log space. An exact ratio appears only when the tool computes it from
runs read one by one: $k$ runs held and $m$ failed give $(P("held"|H) slash P("held"|R))^k ((1 - P("held"|H)) slash
(1 - P("held"|R)))^m$, each run an independent unit. Jeffreys (1961) and Kass and Raftery (1995) give verbal grades
of the same kind; in Kass and Raftery's, ratios of 1 to 3 are barely worth a mention, 3 to 20 positive, 20 to 150
strong and above 150 very strong. (Those bands are taken from secondary sources; the scanned original could not be
read here.)

*Example.* The team lead sets the prior that the controller saves energy in a mild climate at 0.3, because the one
study found was in another climate. Prediction A is that the controller uses at least 10% less energy than the control at
equal comfort. Its rival: the savings come from a lower set point, not from better control. The team writes
$P("held" | H) = 0.8$ and $P("held" | R) = 0.3$. Prediction B is that the controller does not use _more_ energy than the
control; under the rival it holds too, so $P("held" | H) = 0.9$ and $P("held" | R) = 0.85$. A and B read the same
runs. The study found savings in a cold climate with a ratio of 5 there; read into the mild climate, a near scope, it
moves one step toward 1, to 2.

#tbl(
  columns: (2fr, auto, auto, auto),
  align: (left, right, right, right),
  [*Step*], [*Ratio*], [*Belief, coarse (computed)*], [*Belief, unrounded*],
  [Prior (team lead: a study in another climate)], [], [0.300], [0.300],
  [A held], [2.67, rounded to 2], [0.462], [0.533],
  [B held: the rival passes it too, and it reads A's runs], [1.06, rounded to 1], [0.462], [0.533],
  [The study, one step toward 1], [2], [0.632], [0.696],
)

Dialectic computes the coarse column: the belief is _about as likely as not_ (0.63). Unrounded ratios would have made
it _likely_ (0.70). The rounding costs a word here, and that is its purpose: a second digit in a hand-set probability
is not evidence. B, a test any controller passes, moved nothing; and even with a larger ratio it would
not have counted beside A, because the two read the same runs.

== Evidence that is not independent

Bayes' rule multiplies likelihood ratios, and it is right to do so only if the evidence is independent given the claim.
Dialectic keeps two defences. The first is the group: evidence from one group of runs counts once in each direction, so
that several predictions read from one seed group are one piece of evidence. A group is something a person names, and a
team can work around it without meaning to. A team finds a result, changes the method in response, and runs again; it
registers the new run as a group of its own, because the runs are new. The second run is informed by the first, and the
third by the second, and twenty such follow-ups would multiply as twenty independent pieces of evidence, though each
only repeats what the method was changed to achieve. The same happens when a forecaster registers a prediction after
tuning the method on the very cell it tests: the probabilities it states favour a claim that the tuning was meant to
make hold. We add two records for these.

*A lineage* (`dialectic lineage NAME --group G --group H …`, the event `Chained`) is a record that several groups are one
lineage: runs made one after another on the same question, each informed by the last. A lineage counts as one group
does today. Within a cell, a claim takes the strongest ratio for it and the strongest against it among all the
evidence of the lineage's groups. A group that no lineage names is its own lineage, so a store with no lineage reads as
before. Four rules fix the rest:

- *Lineages join.* Writing `lineage` again under the same name adds groups, because a lineage's groups are a set that
  only grows. A group that two lineages name makes them one lineage, whatever the order of the declarations, and the
  joined lineage keeps both names. The alternative was to refuse the second declaration. Joining is chosen because a
  reading then never fails over a lineage and never depends on the order in which two copies of a store were merged:
  the lineages of a reading are the connected groups of its declarations. We also err toward counting less, which is
  the side that these records exist to take. The cost is that a typed name that is another lineage's group joins the
  two without a refusal; `show` lists each lineage with its groups, so a reader sees what was counted as one.
- *A lineage belongs to its instant.* The event is dated like every other. A reading at an instant before the
  declaration does not see it, and counts the groups apart, so "what did we believe before we noticed the follow-ups
  were one lineage" is a reading.
- *An untrusted writer's lineage is a claim.* A lineage can move a belief, so a reader that does not trust its writer
  reads the groups apart, as it reads that writer's outcomes.
- *A lineage of one group, or of groups that no evidence names, changes nothing.* Units for the imprecision downgrade
  also count once per lineage, with the largest number of seeds among its evidence.

A lineage never counts a direction for more than its groups do apart: within a cell, the evidence for the claim is at
most the sum of the groups' strongest, and the evidence against is too (a law test checks it). The two directions
together are another matter, because a lineage counts a failure once, as a group does. Take one group at 20 for the
claim and two groups at 1/2 against it, in one cell: apart they read 20 × 1/2 × 1/2 = 5, and as a lineage of the two
failures 20 × 1/2 = 10. So a lineage is declared over groups that were informed by each other, and not over failures
to hide them. The usual case, follow-ups that all agree, only loses evidence by being declared one lineage. In the
worked example, three follow-ups of ratio 5 in the cold climate read 125 and put the energy claim at 0.995; declared a
lineage, they read 5, and the claim is at 0.896.

*A pool* (`dialectic pool NAME --cell C --cell D …`, the event `Pooled`) is for the same over-count along the other
axis. A claim is tested cell by cell, and a team may register one forecast for each member of a family: eight houses
drawn from one generator, run with one specification and one learner. Each member is a cell of its own, so a lineage
cannot merge them, and eight correlated outcomes would count as eight independent trials. A pool is a record that these cells
are samples of one system under one learner configuration, so evidence on them is one sample. A unit of evidence is
then the evidence of one lineage in one pool: a claim takes the strongest ratio for it and the strongest against it
among that evidence, and adds one log ratio per pool, as it adds one per cell where no pool is declared. A cell that no
pool names is its own pool, so a store with no pool reads as before. The pool is also the counting unit for the
next-cell generality, because its members are one system: a pool is one trial of "it holds here" in the Beta, and a
claim's scope counts a pool once. The rules are those of a lineage, applied to cells:

- *Pools join.* Writing `pool` again under the same name adds cells, because a pool's cells are a set that only grows.
  A cell that two pools name makes them one pool, whatever the order of the declarations, and the joined pool keeps
  both names. The reasons are those given for lineages: a reading never fails over a pool, and it errs toward counting
  less. `show` lists each pool with its cells.
- *A pool belongs to its instant.* A reading at an instant before the declaration counts the cells apart.
- *An untrusted writer's pool is a claim.* A pool can move a belief, so a reader that does not trust its writer reads
  the cells apart.
- *A pool of one cell, or of cells that no evidence names, changes nothing*, and a pool of one cell is not shown.
  Pooling cells never changes GRADE's count of units for the imprecision downgrade, which already counts once per
  lineage whatever the number of cells it read.

Like a lineage, a pool never counts a direction for more than its cells do apart: within a pool, the evidence for the
claim is at most the sum of the cells' strongest, and the evidence against is too (a law test checks it). The two
directions together can grow, for the reason given for lineages: a pool counts a failure once. So a pool is declared
over cells that are samples of one system, and not over a failing cell to hide it. In the worked example, four
simulated houses read by one group, each at a ratio of 5, put the claim about any house the generator draws at 0.996;
declared one pool, they read 5 and the claim is at 0.682. `show` then reads "tested in 1 of 1 setting", where it read "tested
in 4 of 4 settings".

*A tuned mark* (`dialectic tuned NAME --why TEXT`, the event `Tuned`) is a record that a prediction was registered after the
method was tuned on the cell it tests. It is its own event, written after the fact by anyone who knows how the forecast
was made, so a prediction registered blind is never edited. Dialectic moves a marked prediction's ratio one step toward 1 on
the coarse scale, as a paper from a near scope does: 100 reads 20, 20 reads 5, 5 reads 2, and 2 reads 1. An exact
ratio from runs read one by one is rounded to the nearest step first, then moves. One step is the unit of evidence we
already use, and the size of the discount for a neighbouring cell. It is not larger, because the outcome of a
run is still an observation: the tuning inflated what the forecaster stated, and not what the runs showed, and the
rating's downgrade discounts the prediction a second time. It is not smaller, because a step is the least that the
coarse scale can express. A tuned
prediction that is still open is priced by the ratios it will carry, so it is expected to move a belief less than an
untuned one with the same probabilities. GRADE takes one downgrade, `tuned`, however many marked predictions there are,
as it takes one for `selective`. The two differ: `selective` is a concern written with a result, about arms that were
not run or a reading chosen among several, and it moves no ratio; the tuned mark is about the registration, and moves
the ratio. A tuned mark names a registered prediction and is dated at or after its registration, and, like a lineage,
an untrusted writer's mark is a claim. In the worked example, a retest with a ratio of 5 that held takes the real-house
claim from 0.429 to 0.789 untuned, and to 0.600 when marked tuned. One step is a convention, and the store holds what is
needed to revisit it: the forecasts of marked and unmarked predictions, each scored by its Brier score.

*An indirect mark* (`dialectic indirect NAME --why TEXT`, the event `Indirect`) is a record that a prediction, a reading or a
paper bears on its claim only indirectly: its cell is a cell of the claim's scope, but it stands in for the thing the
claim is about, as a control run or a variant of the method does. Without the mark, a claim
about a delivered method that counts a control's cell among its tested cells reads more general than the evidence
shows. Like a tuned mark, the mark is its own event, written after the fact by
anyone who knows what the cell is, and it can follow an outcome, because indirectness is about the cell and not about
the result. Dialectic does three things with it:

+ It moves the record's ratio one step toward 1 on the coarse scale, as a tuned mark does. A record with both marks
  moves two steps, and the steps add. An open prediction is priced by the ratios it will carry.
+ It makes the record's cell no tested pool of the claim. The claim's `tested_pools`, the count beside its confidence and the Beta
  of its next-cell generality are found from the direct evidence alone: a pool is tested only where some record is
  not marked. So marking the only record in a cell removes the cell from the tested pools, and marking one of several
  leaves the pool tested and the generality as the others give it. The belief still takes the discounted ratio, because
  the record is evidence about the claim, only weaker; it counts once in each direction within its unit, as every
  record does.
+ It adds `indirectness` to GRADE's downgrades, once however many records are marked, as a record from a cell outside
  the claim's scope already does. A claim that has both gets the one downgrade.

A mark names a registered prediction, a reading or a paper, and is dated at or after it. The store refuses a mark on a
name with no record, on a claim or any other record that names no cell, a mark dated before its record, and a second
mark on the same record, and, like a lineage, an untrusted writer's mark is a claim. `json` shows it as `"indirect":
true` on the record's entry in its claim's evidence, and `show` lists the marked records. In the worked example, a
reading from a bench rig that stands in for a real house takes a claim from 0.985 to 0.943, its tested cells from 2/2
to 1/2 and its next cell from 0.625 to 0.523.

*An uninformative mark* (`dialectic uninformative NAME --why TEXT`, the event `Uninformative`) is a record that a
registered prediction was a test its rival would have passed too: a control that does nothing already meets its line,
so the line does not tell the claim from the rival. The first rule for numbers says that such a test has a ratio of 1.
Before the outcome, the registrant states the two probabilities, and a registrant who sees that the rival passes
too registers them equal, or withdraws the prediction. After the outcome, the registrant may not have known, and the
store refuses a withdrawal, because a failure must not be withdrawable. The mark is the record that the test was
blind, and it can follow the outcome, because what the rival would have done does not depend on the result. Dialectic
does four things with it:

+ It makes the prediction's ratio exactly 1 once the prediction is read, whatever its outcome, its stated probabilities
  and its other marks. A tuned mark and an indirect mark discount a ratio and leave it where it was on the side of 1;
  this mark takes it to 1, so the other marks have nothing left to move. The prediction then moves no belief: a claim's
  belief with it is the belief with its outcome never written. An open prediction marked uninformative is listed among
  the open tests with a movement of 0, because its line, once read, will carry no ratio.
+ It makes the prediction's cell no tested pool, as an indirect mark does, unless another record there is direct and
  informative. The pool count is a count of trials of the claim, and a trial that both the claim and its rival would
  have passed is not one. Without this the count beside the claim's confidence would take in a cell that moved
  nothing, and its Beta, which already ignores a ratio of 1, would disagree with that count.
+ It leaves the prediction out of the rating: the start, the units, every downgrade and the large-effect upgrade are
  those of the claim without it, as the belief is.
+ It leaves the outcome and the forecast in place. The registrant's forecast was made and judged, so the Brier score
  of the marked prediction is unchanged, and so is the base rate. A prediction registered after the marked prediction's
  outcome takes its belief from the evidence as the reader now reads it, as it does after a tuned or an indirect mark, so
  its implied forecast follows the mark.

A mark names a registered prediction, and is dated at or after its registration. The store refuses a mark on a name
with no record, on a claim, on a reading or a paper (their ratios are typed, with no rival to meet the line), a mark
dated before the registration, and a second mark on the same prediction. As with a lineage, an untrusted writer's
mark is a claim. A failure marked uninformative loses its pull on the belief, so the reason is part of the record, and
`show` lists the marked predictions on a line `uninformative:`. `json` shows `"uninformative": true` on the
prediction's entry in its claim's evidence. In the worked example, a prediction that held takes a claim from 0.4
to 0.571 and its tested cells from 0/1 to 1/1; the mark takes the claim back to 0.4 and 0/1, and the Brier scores do
not move.

*A withdrawal* (`dialectic void NAME --why TEXT`, the event `Voided`) is a record that a registered prediction's test will
never be read: its runs were found invalid before anyone read them, or were never made. Without it such a prediction
stays an open test for ever, with a price, and its registrant's forecast can never be scored. A
withdrawn prediction is kept and shown, moves no belief, takes no part in the generality or the rating, is not
scored, and is not listed among the open tests. The rule is one-sided, so a withdrawal stays honest: the store writes a
withdrawal only while the prediction has no outcome, and writes no outcome after one, so a line that was read and
failed cannot be withdrawn. Like a tuned mark, it names a registered prediction, is dated at or after the
registration, and is a claim when its writer is not trusted.

== Confidence: GRADE's ratings, mapped to experiments

In GRADE, which the WHO and Cochrane use for health evidence, the certainty of a conclusion is high, moderate, low
or very low. Randomized trials start high and observational studies low. Five things lower the rating by one or two
levels: risk of bias, inconsistency, indirectness, imprecision and publication bias. Three raise it: a large effect, a
dose-response gradient, and confounding that could only have shrunk the effect (GRADE handbook, 2013). In a research
project they read as follows:

#tbl(
  columns: (auto, 1fr),
  [*GRADE*], [*In an experiment, as dialectic reads it from the record*],
  [Starting level], [Evidence from a pre-registered prediction on four or more independent seeds starts high. An
    exploratory or post-hoc reading, a single run, and a paper start low.],
  [Risk of bias], [An asymmetry in the setup: arms on different machines or budgets, a handicapped control, a scorer
    that differs between arms. We mark the evidence `asymmetric` in the record.],
  [Inconsistency], [Evidence that points in both directions: some ratios above 1 and some below.],
  [Indirectness], [Evidence from a cell outside the claim's scope, a paper whose scope differs from the claim's, or a
    record we mark `indirect` because its cell only stands in for the thing the claim is about.],
  [Imprecision], [Fewer than four independent units in all. Each group's units count once, however many predictions
    read it or in how many cells, and learners that share data are one unit. The groups of a lineage count as one
    group.],
  [Selective reporting], [GRADE's publication bias: arms that were not run or not explained, a reading chosen among
    several. We mark the evidence `selective` in the record.],
  [Tuned], [A prediction registered after its method was tuned on the cell it tests. We mark the
    prediction `tuned` in the record, and dialectic then moves its ratio one step toward 1. It is its own downgrade, because it is a fact
    about the registration, where the others are concerns written with a result.],
  [Large effect], [A cell whose evidence nets to a ratio of 100 or more, either way. GRADE's other upgrades (a
    dose-response gradient, confounding that could only shrink the effect) are not computed yet.],
)

Dialectic computes the level from the record: high counts 4 and low 2, each downgrade subtracts one and each upgrade
adds one. It reports the level in the IPCC's five words (GRADE's moderate is _medium_), keeping _very high_ for a high
rating that was also upgraded. A parent's confidence is the lowest of its parts', as in GRADE, where a conclusion is rated by its
weakest critical outcome. A prediction registered after its outcome is not a prediction: it is recorded as a reading,
and starts low.

*A confidence stands with its count.* The word says how good the evidence is, and not how widely the claim was tried:
four seeds in one cell start a rating high. So dialectic never says the word alone. Beside it stands the number of
settings where the claim was tested: "high confidence, tested in 1 of 3 settings". _Setting_ is the reader's word for a
cell, because a cell can be a climate, a task, a system or a kind of house, and most of these are no place. The count is
of the tested pools of the claim's scope over the pools of its scope. Evidence from outside the scope tests none of its
settings. The count changes no rating.

A claim made of others takes the lowest word of its parts, and the count of a part that has that word: "low
confidence, from a part tested in 1 of 3 settings". A sum or a union of the parts' cells would read as if the whole claim
had been tried in each. Of several parts with the lowest word, dialectic takes the one tested in the smallest share of
its settings, and of those the one with the most settings, so the order of the parts changes nothing.

*Generality as trials.* A claim about where something holds is tested cell by cell. Each tested cell is one trial of
"it holds here", and a Beta distribution over the share of cells where it holds carries both numbers: its mean is the
belief that the claim holds in the next cell of its scope, and its concentration counts the evidence. Each cell adds
its own belief as a fractional success, starting from the prior with the weight of two cells. In the example, the
prior 0.3 gives Beta(0.6, 1.4); the mild climate at 0.63 and the cold one at 0.81 make the mean 0.511 with
concentration 4. Adding the hot climate, where a strong failure (ratio 1/20) leaves 0.02, makes it 0.413 with
concentration 5. The probability that the claim holds in all three, if the cells were
independent, is 0.011. Cells declared one pool are one
trial, since they are samples of one system.

*A claim about most of its scope* (`dialectic most CLAIM --why TEXT`, the event `Most`). Bayes' rule adds one log ratio
a pool, which is right for a claim that is one statement about the cells where it is tested: every pool bears on the
same statement. "The controller saves energy in most climates" is another kind of statement. It is about a share, and it can be
true where one climate fails. Added as log ratios, its pools say that it is certain once it has held in a few more climates than it failed in:
ten that held at 5 and five that failed at 1/5 read as ten less five, a ratio of 3125, though a third of the climates failed.

A `most` mark says that a claim is of that kind, and dialectic then weighs the share $t$ of the scope in which the claim
holds. A pool whose evidence has the ratio $r$ is $t r + (1 - t)$ times as likely as if the claim failed there: with the chance $t$ it is a
pool where the claim holds. The claim says that $t > 1/2$, its prior is the probability of that before any evidence, and within each half
every share is as likely as any other. So

$ "odds"(t > 1/2 | r_1, ..., r_n) = "odds"(t > 1/2) dot
  (integral_(1/2)^1 product_i (t r_i + 1 - t) dif t) / (integral_0^(1/2) product_i (t r_i + 1 - t) dif t) $

which is still Bayes' rule, with the rival that the claim holds in at most half of its scope. Dialectic computes it exactly. The ten and five
above give odds of 8.2 and not of 3125. With no evidence the claim reads its prior, a pool with a ratio of 1 moves nothing, and one pool, however
decisive, multiplies the odds by less than 3: one climate says little of most climates.

The same share gives the belief that the claim holds in the next pool: the mean of $t$. The Beta above is a poorer answer
for such a claim. It reads each pool from the claim's prior alone, so with a prior of 0.3 a pool that held at 2 counts as 0.46
of a success, and forty such pools of forty leave the next one at 0.45. The share learns how often the claim holds from the
pools themselves, and reads 0.95.

== Scored forecasting

The Good Judgment Project won IARPA's forecasting tournament by training forecasters, putting them in teams, tracking
the best and aggregating statistically, and it scored every forecast by its Brier score (Mellers et al., 2014; Brier,
1950). Dialectic does the same with predictions. A registered prediction implies a forecast:

$ P("held") = p dot P("held" | H) + (1 - p) dot P("held" | R) $

where $p$ is the claim's belief from the evidence read before the prediction was registered, as the store's history
dates them. It is 0.45 for prediction A above.
When the outcome is recorded, the forecast gets its Brier score $(P("held") - o)^2$, per person and per agent
(`dialectic score`; the log score is not computed yet). So the people and agents who set priors and ratios are
measured for calibration, and a forecaster who claims diagnostic value that is not there is found out.

If a project already has many registered predictions with recorded outcomes but no stated probabilities, we should not
back-fill probabilities, because they would be written knowing the answers. Instead:

+ Its base rate is a reference-class forecast. If 71% of its predictions held, a constant forecast of 0.71 has a Brier
  score of 0.206, and every forecaster must beat that on new predictions.
+ The base rate split by the kind of line (an improvement, no cost, an order between arms) shows which lines are
  informative: a kind of line that almost always holds has little diagnostic value.
+ For new predictions, we state $P("held" | H)$ and $P("held" | R)$ at registration, which makes the forecast a by-product of
  the model.

An old prediction is recorded with its outcome and a coarse ratio for that outcome (`dialectic recall`). It moves the
belief and counts toward the base rate, and it has no forecast to score. In the example, A and B were both registered
before the runs they read, so both forecasts start from the prior 0.3: A (the team lead, 0.45) held and scores 0.302,
and B (the engineer, 0.865) held and scores 0.018. An old pilot prediction failed. Two of three held, so the base rate
scores 0.222: the engineer beat it and the team lead did not. (An earlier version of this example made B's forecast
from A's outcome, 0.87, because B came after A in a file; but B reads A's runs, so it was registered before A's outcome
was known, and the store's history says so.)

= Higher-level conclusions

A question rests on claims, and a claim on narrower ones. A parent's belief comes from its children's by probability.
For an "and" of children $p_1, ..., p_n$, the Fréchet bounds hold whatever the correlation:

$ max(0, sum p_i - (n - 1)) <= P("all") <= min p_i $

with the product in between when the children are independent. For children at 0.9, 0.8 and 0.6 this is 0.300 to
0.600, and the product is 0.432. For an "or", the bounds are the largest child (0.900) and $min(1, sum p_i)$ (1), with
0.992 if the children are independent. Dialectic always reports the interval, and a point estimate only where the
record marks the children. Children marked independent take the product rule. Children marked correlated (they share
runs or seed groups) take the upper bound of an "and" (the minimum) and the lower bound of an "or" (the maximum), so
that a shared run does not lower the parent twice. An unmarked parent has no point, so the goal may not name it. In
the example, "the controller is worth deploying" is all three claims, unmarked, and reads [0.000, 0.400].

The upper bound of an "and" is FPL's "and" at $p = -infinity$. This is one place where the two agree exactly: when the
children are perfectly correlated, the probability that all of them hold is the weakest one's.

A parent's _usefulness_ comes from FPL, through the goal tree of the next section. Belief and usefulness are kept
apart: how likely a claim is to be true is a separate thing from how helpful it is to the task.

= Usefulness and urgency: FPL

A question's goal is a tree in FPL. Its leaves are what each claim delivers if it holds, calibrated as a fulfillment:
"saves 20% of the energy" may fulfil the energy requirement at 0.8. Its edges show how the goal ranges over its parts:
"reliably" is an "and" (in every realm or cell the question asks about), "possibly" an "or". Metrics are separate
leaves, never added.

The goal is a Prodrome term, built from Prodrome's constructors and read by Prodrome's evaluator, so that a store can
hold it unchanged. Each leaf is `Ref(claim)`, bound to the claim's expected delivery when the goal is read. "All" is
`Least` (the minimum) without an exponent and `Conj` (the power mean, $p$ in [-32, 0]) with one. Prodrome has no
complement, but its gate does: `Gate(x, Flat(0))` reads $max(1 - x, 0) = 1 - x$, the implication of falsehood. "Any" is
then the complement of "all" over the complements, by De Morgan's law. Dialectic writes no power mean of its own. The
goal is valued at the instant of the reading, so that a goal holding a deadline reads correctly.

The *usefulness* of a claim is how much its holding adds to the goal: the goal with the claim holding, less the goal
with it failing, with the other claims at their expected delivery (belief times delivery). A part of a parent the goal
names is useful through its parent. In the example, the goal is
`Least([Ref(saves_energy), Ref(trains_in_an_hour), Ref(few_real_days)])` over energy (belief 0.632, delivers 0.8),
training in an hour (belief 0.4, delivers 1.0) and fewer than thirty real days (belief 0.429 after the failed pilot,
delivers 0.7). The expected deliveries are 0.506, 0.400 and 0.300, and the usefulness of the hour claim is 0.300.

The *price* of a test is its value of information: the claim's usefulness times the expected movement of its belief.
The movement comes from the registered likelihoods, so it needs no separate guess:

#tbl(
  columns: (1.6fr, auto, auto, auto, auto, auto),
  align: (left, right, right, right, right, right),
  [*Test of the hour claim (belief 0.4)*], [*P(held)*], [*Belief if held*], [*If failed*], [*Expected movement*],
  [*Price*],
  [Strong: $P("held"|H) = 0.9$, $P("held"|R) = 0.2$], [0.480], [0.750], [0.077], [0.336], [0.899],
  [Weak: $P("held"|H) = 0.9$, $P("held"|R) = 0.8$], [0.840], [0.429], [0.250], [0.048], [0.986],
)

The price is $1 - u dot "movement"$, so low is urgent, as in Prodrome. It is the term
`Gate(Importance(2, Conj([u, m], 0)), Flat(0))`, since a product is the square of a geometric mean.
Prodrome's mean reads a member below 0.001 as 0.001, so a test that cannot move a belief costs at least 0.999, not
exactly 1; a law test pins that floor, so that a change of Prodrome's clamp shows here. The strong test comes first
(`dialectic tests`). The price shows how
much a test could teach about what matters; its cost in samples, wall clock and tokens is weighed beside it, metric by
metric. A decision-theoretic value of information (the expected gain of the best action after the test) is the exact
form. It needs the decisions written down, and the expected movement stands in for it until they are.

== Goal edges: usefulness below the named claims

A goal that names only the top claims leaves a mechanism claim, learned on the way to them, with a usefulness of 0:
nothing connects it to the goal. `dialectic serve CHILD --to PARENT --weight W` writes a *goal edge*, which says that
the child is relevant to the parent and carries a share $W$, above 0 and at most 1, of the parent's usefulness. A claim may serve
several parents, so the edges form a directed acyclic graph. A parent's weights sum to at most 1, and a write that
breaks this, serves a claim from itself or closes a loop is refused.

The usefulness of a claim $c$ is

$ u(c) = min(1, d(c) + sum_(c -> q) W_(c q) dot u(q)), $

where $d(c)$ is the usefulness as defined above: the goal with $c$ held at 1, less the goal with it at 0, every other
claim at its expected delivery. It is 0 for a claim the goal does not reach. The parents are read before the children,
so a claim that feeds several parents sums their pulls, as issue 6 asks. Through one parent a child's pull is at most the
parent's usefulness, because $W <= 1$.

An edge is not evidence that its parent is achieved, so it changes nothing else. It leaves the goal's term, every
delivery, every belief and the goal's value as they were, and it leaves the usefulness of every claim that is not below
the parent as it was. A claim on an edge need not deliver anything, because only $d$ reads a delivery. In the example,
`one_number` delivers nothing by itself and is not named by the goal. It serves `few_real_days` with a weight of 0.6,
and its usefulness is $0.6 times 0.700 = 0.420$ where it was 0.

*Belief and usefulness are two graphs.* `compose` says what makes a claim true, and its edges carry belief by the
Fréchet bounds. `serve` says what a claim matters to, and its edges carry usefulness. A claim that is composed of
others need not serve them, and a claim may serve what it is not part of. Serving never changes a belief, and composing
never changes a usefulness except through the claim's own delivery.

= Proposals and the plan

A research project picks its next action by value. A *proposal* (`dialectic propose NAME --says TEXT --cost HOURS`) is an
action not yet taken: an experiment, a paper to read, an instrument to build. The *cost* is in hours of the scarce
resource (an engineer's time, or machine time when that is what limits the project), and is above 0. A proposal may name

- `--test CLAIM:P_HELD_IF_CLAIM:P_HELD_IF_RIVAL`, a line it would register, with the two probabilities a prediction
  states, on a claim tested directly;
- `--adopt CLAIM:P_HELD_IF_CLAIM:P_HELD_IF_RIVAL`, the same for a claim that a method works, where the method is
  adopted if the line holds and left out if it fails;
- `--delivers CLAIM:DELTA`, the rise in $[0, 1]$ of that claim's delivery if the action succeeds;
- `--requires PROPOSAL`, a proposal that must be done first;
- `--works P`, its chance of succeeding, 1 when absent.

Its *information* is the sum, over its tests, of the claim's usefulness times the expected movement of the claim's
belief. The movement is the one the price table above computes from the two probabilities, and is the same code.

Movement counts a failure as much as a success, and the belief expected after a test is the belief before it, so
movement values an action that builds a method as it values one that only reads. A test of a method carries a decision,
written down: adopt the method if the line holds, leave it out if it fails. This is the decision-theoretic value of
information that the price stands in for, for the one case where the decision is known. A method adopted while its
claim is false adds nothing, and a method left out costs nothing, so the gain is the claim's usefulness when the claim
holds and the line shows it. A proposal's *adoption* is the sum, over its `--adopt` tests, of $u dot P("claim") dot
P("held" | "claim")$. It lies in $[0, u]$ and grows with the belief, where movement is 0 for a claim already sure. In
the example, a night setback that serves `saves_energy` at 0.5 has usefulness 0.210 and belief 0.5, and a two-week trial
that holds with probability 0.8 if it works is worth $0.210 dot 0.5 dot 0.8 = 0.084$ to adopt; its movement would give
0.053.

Its *progress* is the sum, over what it delivers, of the claim's usefulness times DELTA. Its *value* is $v = "works" dot
("information" + "adoption" + "progress")$. A proposal registers no prediction: when it is run, its lines are registered with
`predict` as always, and the two are not coupled.

Doing an action may open another. The *index* of a proposal is the Gittins index of the best chain that starts at it
through proposals that require the one before. For a chain $x_0, x_1, ..., x_k$, with $T_t$ the cost of the steps
before step $t$ and $gamma$ the discount per hour,

$ "index" = max_k (sum_(t <= k) gamma^(T_t) (product_(s < t) "works"_s) v_t) / (sum_(t <= k) gamma^(T_t) (product_(s < t) "works"_s) c_t). $

A step counts only if the steps before it worked, and costs only if they did. The prefix of one step is the proposal
alone, so the index is never below its own $v / c$. A proposal with no usefulness in any of its tests and lifts has
value 0 and index 0. A later step may require other proposals too, and joins a chain when they are done or earlier in
it. `dialectic plan` prints the open proposals that can start by index, then those that wait for a requirement that is
not done, with the index of their own chains as if it were. `done` and `drop` (with `--why`) end a proposal and take it
out of the plan; dropping a requirement leaves what needs it waiting. `dialectic json` lists every proposal with its
index.

= The seven questions under this proposal

== 1. What belief means

A probability that the claim is true within its scope. Confidence is reported beside it, and usefulness is kept apart.

== 2. Scope composes

A claim's scope is a set of cells. A prediction bears on the cells it ran in. Evidence from another cell is indirect
(a GRADE downgrade), and a paper's ratio is discounted. An untested cell inside a scope reads as the Beta mean of the
tested ones, with low confidence; it never reads as "no value". A realm-2 result supports a realm-1 claim only through
a claim of its own, _the simulated houses predict the real one_, which has its own belief.

== 3. Two flows

A parent's belief is computed from its parts' beliefs by probability (the Fréchet bounds, and products where
independence is marked). A claim's usefulness is computed down the goal tree by FPL. The price of a test combines them: usefulness times expected movement.

== 4. No double counting

Evidence from the same runs counts once in each direction: when several predictions read one seed group, a claim takes
the strongest ratio for it and the strongest against it, not the product of all of them. Learners that share data are
one unit. A paper that reuses a run's data is not a second source. Groups of runs made one after another on one
question are one lineage, declared as such, and count as one group. Cells that are samples of one system under one
learner configuration are one pool, declared as such, and count as one cell. A parent marks the children that share
runs.

== 5. Failures do not average away

Bayes' rule does not average; it weighs. One strong failure (1/20) against seven agreeing results of ratio 2 still
leaves 0.865 from a prior of 0.5, because seven independent, diagnostic results outweigh one. That is right only if
they are independent and diagnostic, which is what we check in ACH's sixth step: how sensitive the conclusion is to a few
critical items. If the seven were tests that the rival also passes, their ratios are 1 and the failure leaves 0.048.
And for a claim about generality, the failed cell stays a failed trial in the Beta, whatever the other cells say.

== 6. Who sets the numbers

People set priors, with their names and reasons. Registrants set likelihoods before the run, and their forecasts are
scored. Outcomes are read from the run's records against the line written before it. Each writes under an actor name
of its own, and the actor of a record is its author. Agents may do any of these as untrusted writers: a reader that
does not trust an agent reads its outcomes, recalls, readings and papers as claims, kept and shown beside the confirmed
reading but moving no belief, and both readings are printed where they differ. A prediction an agent registers binds
and still proves its time, because its object exists in the history before the run's record.

== 7. Goodhart

A tree that prices experiments tempts us to run whatever moves the number. What resists it: likelihoods registered
before the outcome; the rival rule, which gives an easy test a ratio of 1; scoring every forecaster; GRADE's downgrade
for selective reporting; a conjunction's belief, which can only fall when parts are added; and, in the usefulness tree,
FPL's minimum, which padding with easy requirements does not raise. Before the tree's prices are trusted, rank a few
states of a project by hand (everything replicated, one strong cell, contradicted in one cell, nothing run) and check
that the computed beliefs and prices rank them the same way.

= The alternative: FPL as the belief algebra

In an earlier draft we composed belief itself with FPL: a "surety" in [0, 1], "and" as the minimum, "or" as the maximum, and
a failure as a "not" that caps its claim. It has real merits, and the comparison shows where it breaks:

#tbl(
  columns: (1.6fr, auto, auto, auto),
  align: (left, right, right, right),
  [*Case*], [*FPL, min or max*], [*FPL, $p = 0$*], [*Probability*],
  [Saves energy in three climates: 0.8, 0.8, 0.35], [0.350], [0.607], [0.224 (independent)],
  [Four parts at 0.8], [0.800], [0.800], [0.410],
  [The same with one part split in two], [0.800], [0.800], [0.328],
  [An "or" of mechanisms at 0.5, 0.3, 0.3], [0.500], [0.374], [0.755],
  [The same with five guesses at 0.2 added], [0.500], [0.270], [0.920],
  [Eight agreeing seeds, ratio 3 each], [by a rule, 0.9], [], [0.9998],
)

- FPL's minimum does not punish refining a claim, ignores a shared run, and does not let guesses add up. But it holds
  no odds: four parts at 0.8 read 0.8, though all four hold with probability 0.41 if they are independent.
- Probability punishes depth correctly when the parts are independent, and the Fréchet bounds show what is known when
  they are not. Its known failure, counting correlated evidence many times, is answered by seed groups and by counting
  a run once in each direction, not by changing the algebra.
- The power means between the extremes ($p = 0$) are neither: they let a failure average away and let easy parts pad a
  claim.

So FPL is not the belief algebra. It still fits in four places: the goal tree and its usefulness; urgency, which is a
Prodrome price; the calibration of a measurement into a fulfillment inside a prediction's line (worst, acceptable,
good); and the bounds, where the minimum is the probability of an "and" of perfectly correlated parts.

= Records in a store

The records live in a Prodrome store from the first one written. Three rules of this note are facts of history: a
prediction's outcome is written once, its probabilities are written before its outcome, and it is registered before its
run. A file edited in place holds none of them, because nothing in it shows which line was written first. A store keeps
all three: it only adds objects, each named by the SHA-256 of its bytes and resting on what its writer held, so a
record cannot be changed afterwards and its place in the history cannot be faked.

*One store per audience.* A store is the unit that a team shares, and an object cannot move to another store,
because every object names the store's first object, its _genesis_. So a team keeps one store for each group of
readers (the team, the public), and not one store per kind of record: inside one store a prediction names its claim and
a run its predictions with nothing new. Prodrome's guide "A store you can share later" lists the choices that cannot
change after the first object, and dialectic keeps them. `dialectic init DIR` writes the genesis, labelled by the
directory's name, so the name should be one the team can publish. Each person and each agent writes under an actor
name of its own from its first record, because the stored events never change and a reader can only tell writers apart
by their names.

*The schema.* A store is opened at a schema, and no object names it. Dialectic's schema is declared as text
(`prodrome-declared`), `init` writes the text beside the objects (`schema.py`), and the schema's name is the SHA-256 of
that text, which a law test pins. A new kind of data is a new event, which gives the schema a new text and a new name;
the test then checks that every event and register of the first text is in the new one unchanged, and a store written
at an earlier text reads with the same answers. Each record is one event, written by one command:

#tbl(
  columns: (auto, auto, 1fr),
  [*Command*], [*Event*], [*What it writes*],
  [`claim`], [`Claimed`], [What the claim says, its prior and why, the cells of its scope, its rivals, and what it
    delivers to the goal if it holds.],
  [`compose`], [`Composed`], [A parent claim: all or any of its parts, and their correlation.],
  [`predict`], [`Predicted`], [A prediction: its claim, cell, group of runs and seeds, the rival, $P("held"|H)$ and
    $P("held"|R)$.],
  [`recall`], [`Recalled`], [A prediction registered before probabilities were asked for, with its outcome and the
    coarse ratio that outcome carries.],
  [`outcome`], [`Settled`], [Held or failed.],
  [`count`], [`Counted`], [Held on $k$ runs and failed on $m$, read one by one.],
  [`observe`], [`Observed`], [A result read without a registered line, with a coarse ratio.],
  [`paper`], [`Cited`], [A paper's ratio in its own scope, and how far that scope is from the claim's.],
  [`run`], [`Launched`], [A launch: its group, the registrations it tests, and its command.],
  [`end`], [`Ended`], [The end of a run: it ended well, it failed, or it was lost and nobody saw it end. The last two say
    why.],
  [`measure`], [`Measured`], [A number measured on a run, with its unit and what it was measured on, and the objects of the
    measurements that it replaces.],
  [`goal`], [`Aimed`], [The goal, a Prodrome term over the claims.],
  [`lineage`], [`Chained`], [Groups of runs that are one lineage. Writing it again under the name adds groups.],
  [`pool`], [`Pooled`], [Cells that are one pool. Writing it again under the name adds cells.],
  [`tuned`], [`Tuned`], [A mark on a registered prediction: its method was tuned on its cell before it was registered,
    and why.],
  [`indirect`], [`Indirect`], [A mark on a registered prediction, a reading or a paper: its cell stands in for the claim's,
    and why.],
  [`uninformative`], [`Uninformative`], [A mark on a registered prediction: its rival would have met the line too, and
    why.],
  [`most`], [`Most`], [A mark on a claim tested directly: it says that it holds in more than half of its scope, and why it is
    read so.],
  [`void`], [`Voided`], [A withdrawal of a registered prediction that has no outcome: its test will never be read,
    and why.],
)

Every event names its entity, the instant its writer gave it, and its actor. An entity is of one kind, the kind of its
events. A command reads its record's instant from `--at`, or from the clock.

*The writer is the event's actor.* No record has a field for its author. The author of a prior is the actor of the claim's
event, and the registrant whose forecast is scored is the actor of the registration. A signature can later prove which
events an actor wrote, which a typed field could not.

*Before is the history.* A record is appended over the heads of its entity, so an outcome's event rests on its
prediction's registration. A prediction's phase only climbs: `registered` is below `held`, `failed` and `counted`, and
those three are incomparable (`Poset::Machine`, inflationary). So the store refuses a second outcome before it writes
any object. Two outcomes written apart, in two copies of a store, read as a conflict that no later write settles; such a
prediction moves nothing and is not scored. A claim's cells and rivals, and a record's concerns, are sets that only
grow (`Inclusion`), and so are a lineage's groups and a pool's cells. Every other register takes the last write (`Discrete`), and two writes that did not see each other
are a conflict until a write that has seen both. A forecast is scored from the evidence read before its registration,
as the history dates them, and not from the order of lines in a file.

*The end of a run and its measurements.* A run is going until somebody writes its end. The ends are a chain by how much each
says was seen: `lost` below `well` below `failed`. So two ends written apart read as the greater one, where two outcomes
written apart are a conflict. A measurement writes no register, because nothing overwrites it. A corrected one names the
objects that it replaces, and the reading takes the measurements that no other replaces. Neither record moves a belief: a
number becomes evidence only when somebody reads it, as the outcome of a prediction or as a reading.
`docs/findings-and-results.md` gives the reasons, and how many runs a store can hold.

*Checks where a record is written.* One function builds a tree from a reading, and it checks names, ranges, kinds,
references, loops and the goal. A command writes a record only when every reading of the store, from the record's
instant on, still builds. A record of a run is checked only at the instants of its own run, because nothing else can refuse
it. So a store that commands wrote never holds a record that a reading refuses. Joined copies of
a store, or another program, can still bring one; the reading then names the first record that fails.

*Readings at an instant, under a policy.* `show`, `tests` and `score` read the store at `--at` (every write, by
default), so "what did we believe before the study" is a reading, not a search through old versions. A reader may name
actors it does not trust (`--untrusted`). Their outcomes, recalls, readings, papers, lineages, pools, tuned marks, indirect marks, uninformative marks, most marks, withdrawals, ends of runs and measurements are then claims: kept and shown,
but moving no belief. What they state before a result (a claim, a registration, a run, the goal) binds, because the
result can be checked against it and its forecast is scored. Where the reading that trusts every writer differs, both are printed.

*Belief is computed in the reading, never stored.* A number written only because other events were written goes stale
silently, and two writers who each compute it conflict on every claim. Where another store must read a claim's price
without running dialectic (a roadmap item priced by the claims it tests), the design is an *assessment*: an event that
holds the computed number, names the version of dialectic that computed it, and rests on the evidence events it read.
A reader then sees when an assessment is older than the evidence, and anyone can compute it again. Assessments are not
built yet, because no reader needs one; whether Prodrome should carry the pattern is an open question there.

*One reading is one value.* A tree is a function of the store, the instant and the writers trusted. Each claim's
belief, next cell, confidence, usefulness and course, the order of the claims by usefulness, what moved a belief last,
the open tests by price, each proposal's worth and the goal's value are functions of the tree. So we compute them once,
as one value (`Weighed::of`), and `show`, `moved`, `tests`, `why`, `plan`, `json` and the page look them up in it. The order of
the plan is a function of this value and of the discount that its reader chooses. The value is not a cache, because
nothing invalidates it: a reading at another instant, under another trust or of a store that has grown is another
value. A law test finds each usefulness and each belief of 300 claims afresh from its definition and compares. Two facts
of the definitions keep the work small. What a claim's holding adds to the goal is 0 for a claim that the goal does not
name and that no claim it names is composed of, so we value the goal twice for each of the others alone. And holding a
claim at 1 or at 0 changes the belief of no other claim tested directly, so the goal is valued from beliefs already
found and no evidence is weighed again for it.

*A row is a claim.* What moved a belief last and what to test next are orders of steps and of tests, and one claim can
have many of each, so it could fill either list. We tell such a list by claim (`rows::by_claim`): each claim
stands once, where its first row stood, and holds its own rows in their order. The order then speaks of claims. A claim is
as urgent as its most urgent test, and as recent as the last step of its belief. A law test holds this for lists drawn at
random: the claims stand in the order of their first rows, no row is lost or stands twice, and a list told again is the
same. The steps of one claim join end to end, so a row says how far all of them took the belief, from its prior to where
it stands. `dialectic moved` and `dialectic tests` show these lists, and `dialectic tests CLAIM` prints every
open test of one claim.

*What a test would make of a belief.* A page shows an open test with the belief after a yes and after a no
(`belief::after`). Both are found by putting the outcome into the reading and weighing the claim again, so a test whose runs
have counted already shows that it changes nothing, and a marked one shows its discounted step. A law test writes each outcome
and compares.

*What is new* to a reader is the difference of two readings (`news::News`): the store, and the part of it below the heads that
it had when they looked (`store::below`). It is not the store at an instant, because a record can arrive after one of a later
date. A law test adds a record with an early date after the look. `docs/desk.md` says how the page keeps the heads.

*A node's context.* Whoever takes up a claim needs to know what it is for, what else would settle the same question,
what is known, and why each thing was written. All of it is in the store, so we compute it (`context::Node`), and nobody
writes a summary from memory. The way up follows two kinds of edge: a claim serves another, or another is composed of it.
Where several ways lead to a claim that the goal names, the context follows, at each claim, the parent that carries most of the
goal, which is the weight of the edge times the usefulness of the parent. A claim can serve one that it is composed of, so the
search looks at each claim once. Each piece of evidence stands once: among those that moved the belief, those that did not,
or the open tests, the most urgent first. A step says why it moved nothing (`belief::Effect`): its ratio is 1, a result of its
unit has counted already, it stands in for a cell of a claim about most of its scope, or the belief had no further to go. The runs name the registrations they test, so the context also says who has taken a test.
`dialectic context` prints this value, and the page of a claim shows it. With `--json`, the evidence of a claim is one list,
the earliest first, and each piece says what it did.

*The picture of a belief.* A belief is a level line that steps at each piece of evidence (`picture::Picture`). Time runs to the
instant of the reading. The height is the log-odds, because Bayes' rule adds log-odds: a ratio of 5 is a step of one height
whether the belief stood at 0.1 or at 0.8. On this scale the seven likelihood words are bands wide enough to read, where on a scale of
probability the outer two would take a hundredth of the height each. The scale ends at 0.002 and 0.998.

*What the declaration language could not express when the schema was written.* Each is written here as the smallest record
that shows it, with what Prodrome offers for it now. The stored events keep their first forms, because an event that
changes its fields leaves the stores written at it unreadable (rule 4 of AGENTS.md). A new event may use a newer form.

- *A real number.* `Predicted(…, held_if_claim=0.8, …)` needs a field of a real type. Dialectic stores priors,
  probabilities and deliveries as integers in thousandths (`held_if_claim=800`) and checks their ranges in the reading.
  Prodrome 0.11.0 has `Real()`, and the value of a measurement is one.
- *A term.* `Aimed(…, term=Least(terms=(Ref(todo='saves_energy'), …)))` needs a field whose type is a Prodrome term.
  Dialectic stores the term's printed text, and the reading parses it and checks its references. Prodrome's main branch
  has `Term()`, and no release yet.
- *An edge to another entity.* A run must rest on the registrations it tests, but a change's deps name only earlier
  writes to its own entity. So `Launched(…, tests=('<the object of A's registration>', …))` names the objects in a
  list of references. Their hashes prove that the run was written after them, but `verify` does not read the list, and
  only the reading refuses a reference to an object that is not a registration of the run's group. Prodrome 0.11.0 has
  `Reference(to='Predicted')`, which an append checks, and a measurement names so what it replaces.
- *A count that only climbs.* `Register(name='runs_held', order=Total(), inflationary=True, …)` is refused, because an
  inflationary register needs a bottom and the integers have none. A count of runs takes the last write instead.
  Prodrome 0.11.0 has `Total(least=0)`, under which a count can be inflationary.

The language has no optional field either, so a prediction registered without probabilities is its own event
(`Recalled`) and not a `Predicted` with two fields left out.

= Prodrome and suzatary-core

suzatary-core is Prodrome's heaviest user. Dialectic can rely on its components now and move with them when they move
into Prodrome: the `stores!` table (one row per store, with its tier, files and writer); headed events (a decision is
`Decided`, `Revised`, `Withdrawn` or `Governs`, and a claim's events have the same shape); the inbox's `Phase`, an
inflationary register whose settled phases are incomparable, as a prediction's are; its text references (`todo:`,
`mail:<hash>`, to which dialectic adds `claim:`, `prediction:` and `run:<hash>`); attachments named by SHA-256; and
`prodrome pages`, which draws a store as Typst pages at one instant.

Dialectic links Prodrome's crates from git, each at one commit after the release 0.14.0, the one that Prosopon names, so that they
resolve to one build of its data crate: `prodrome-term` and `prodrome-fpl` for the terms, and `prodrome-data`,
`prodrome-declared`, `prodrome-dag` and `prodrome-store` for the store. It builds the goal and the price with `mk_ref`,
`mk_least`, `mk_conj`, `mk_importance`, `mk_gate` and `mk_flat`, binds the references with `link_term`, reads the result
with `fulfillment` at the reading's instant, and prints the goal with `print_term`. crates.io holds 0.12.0 and may lag. What Prodrome has added since the first version of this note replaces no code that dialectic writes by hand:

- *A group of objects admitted whole or not at all, the frontier of an entity, and one canonical read of heads and of a
  group* serve a program that receives many objects at once. A dialectic command writes one event, and its check is a
  reading of the whole store (`store::write`), which Prodrome's check of arriving objects does not do.
- *Reading several stores as one list* is for lists of todos. A dialectic reading is of one store.
- *The level of a goal from the work of its todos* (0.14.0) prices a todo by the share of a goal's shortfall that it closes when
  it is done. A claim is not raised by work: a test of it may lower its belief as well as raise it, so the worth of a
  test is the expected movement (`belief::moved`) and not a gain. A project that plans by goals keeps them in a Prodrome store of todos,
  and its goals read the beliefs that dialectic computes.
- *Answers kept by the heads they read* (`prodrome::answers`, 0.14.0) save a program that asks the same question of a growing store many times. A
  dialectic command reads the store once.
- *A field whose type is a term* could hold the goal, which `Aimed` holds as text that the reading parses. `Aimed` is a
  stored event and cannot change (rule 4 of AGENTS.md), so a field of that type would be a second kind of goal beside
  the first, and the reading would parse both.

What changed upstream since the first version of this note:

- *Loops (gh-125)* shipped in 0.11.0 (Prodrome's `docs/design-loops-heal.md`): a reference follows a name, only the
  pieces in force count, todos on a loop read absent at that instant, and a revision repairs the loop. `link` became
  total and returns a schedule of standings, and `LinkError` went. `worth::value` binds each claim's expected delivery
  as the function of one prodrome's entity, links the goal as a term that no entity refers to (`link_term`), and reads
  the standing at the reading's instant. A claim is a constant there, so the standing is always a term.
- *The kernel (gh-127)* shipped in 0.12.0: a definition is an event that carries a body, and a call stores the hash of
  the body. The event `Defined` belongs to Prodrome's todo schema, and dialectic's price is computed outside any store,
  so it uses none. The complement is a definition over `Gate`, as `worth::not` writes it, and no new primitive is
  planned for it.
- *The two needs* that we held back in this note are recorded on gh-127 as requirements from a second user: a price that
  reads a number from its entity's own registers (a claim's belief, so that its urgency follows its evidence), and
  prices on declared schemas, which have none today. Belief itself is not a price: it is a probability, computed in
  each reading outside Prodrome's FPL evaluator, and never stored.

= A staged plan

+ *Decide.* This note, and the same method run on a real project's ledger. The decisions are recorded below.
+ *The reader* (done, in Rust). It computes belief (in log-odds), generality (the Beta), the likelihood word, GRADE's
  confidence, the Fréchet interval of parents, usefulness and the price as Prodrome terms, and Brier scores against the
  base rate. Its laws: a run counts once in each direction, in any order; a ratio of 1 moves nothing; the parent
  interval contains every consistent assignment; the likelihood words partition [0, 1]; "any" is the dual of "all";
  the price floors each factor at 0.001; a lineage of one group changes nothing, and never counts a direction for more
  than its groups do apart, and a pool of cells likewise; a tuned mark and an indirect mark never move a ratio away from 1,
  and the two add; an indirect record is no tested pool and adds nothing to the generality; a prediction marked
  uninformative carries a ratio of 1, so the belief, the generality, the tested pools and the rating are those without
  its outcome, and its score is unchanged; the schema keeps every event stores were
  written at.
+ *Records in a store, from the first user* (done). The declared schema, one command per record, readings at an instant
  under a reader's trust, and the worked example as a script of commands (`examples/heat_pump.console`) that the golden
  test runs against a scratch store, so that it also checks the order of the writes.
+ *A first user.* A team keeps its claims and predictions in a store, computes beliefs beside its hand-set numbers
  for a few weeks, registers new predictions with their two probabilities, and scores them. Each disagreement is read,
  and changes a rule or a hand number.
+ *Prices in the store*, when gh-127 and gh-125 land; assessments first, if another store needs a claim's price before
  then.
+ *Pages and the audit*: forecast scores per person and per agent, and the base rate per kind of line.

= Decisions (the maintainer, 2026-11-28)

+ *Likelihood words: the IPCC's seven core terms only.* Read as the narrowest that applies, they partition [0, 1], so
  every belief has exactly one word.
+ *Ratios: the coarse scale (1, 2, 5, 20, 100) by default; an exact ratio only when the tool computes it from recorded
  runs, never typed by hand.* A second digit in a hand-set probability is not evidence, while a count of runs is.
+ *GRADE: evidence from pre-registered predictions on four or more seeds starts high; exploratory or post-hoc reads
  and single runs start low; risk of bias (asymmetric setups), inconsistency, indirectness (scope), imprecision (seed
  counts, correlated samples counted once) and selective reporting each lower it.* These are GRADE's own factors, read
  as a research project meets them.
+ *Dialectic reports both a claim's belief within its tested cells and its generality to the next cell.* The two answer
  different questions, "is it true where we looked" and "will it hold where we look next", and both are needed.
+ *Dialectic reports a parent as the Fréchet interval, and a point estimate only where correlations are marked.* The interval is what
  is known whatever the correlation, and a point would otherwise assume one.
+ *A parent's next cell is its rule over its parts' next cells.* A part's belief is that the part is true where it was
  tested. A parent that read only beliefs would be established for every system by one part that held on one system:
  an "any" parent over parts tested on one family each read 1.000. So we report two numbers for a parent, as for a claim tested
  directly, and each is composed from the same number of its parts, with the same interval and the same marks.
  The rules are monotone, so a parent generalizes no further than its parts do (a law test).
+ *Papers enter with an indirectness downgrade: their ratio moves one or two scale steps toward 1 when their scope
  differs.* A step of the coarse scale is the unit of evidence we already use, so the discount is written in
  it.
+ *New predictions state P(held | claim) and P(held | rival); old ones are not back-filled; the base rate's Brier
  score is the bar to beat.* Probabilities written after the outcome would be written knowing it.
+ *Licence: MIT, copyright Bassel Mabsout.* It is the plainest permissive licence.
+ *Language: Rust.* The reader then links Prodrome's crates instead of reimplementing them, and builds usefulness and
  prices from Prodrome's terms, so that one evaluator reads them in the tool and in a store. The Python prototype is
  removed; git keeps it.
+ *A Nix flake*: `nix develop` gives the toolchain and Typst, `nix build` the command line, and `nix flake check` runs
  the tests, the format, the lints and the note, as in the maintainer's other repositories, so that the checks run the
  same way on every machine and in CI.
+ *Records in a Prodrome store from the first one, and no TOML at all* (on issue 1). A file cannot show that an outcome
  was written once, that probabilities came before the outcome, or that a prediction came before its run, and those are
  the data the Brier scores rest on; nobody used the TOML form, so it was removed with nothing to migrate, and git keeps
  it. A tree is built only from a store's reading, and records are written only by commands.

= Decisions on lineages and tuning (made for the maintainer, 2026-12-04)

These follow the maintainer's request to count a lineage of follow-ups once and to discount a prediction registered
after tuning. Each is open to change by the maintainer.

+ *A lineage counts as one group does*: the strongest ratio for and the strongest against, within a cell.
+ *Lineages join through a shared group*, and a reading never refuses over one. The alternative, to refuse a group's
  second lineage, would make a store unreadable when two copies that each declared one were merged, because a group
  cannot be taken out of a lineage afterwards.
+ *A lineage is declared by `--group`, repeated*, as `--cell` and `--part` are, and extended by writing the same name
  again.
+ *A tuned mark means that we move a ratio one step toward 1 and lower GRADE's rating by one level* as its own word, `tuned`, and
  not as `selective`, which marks a result and moves no ratio.
+ *Lineages, tuned marks, indirect marks and uninformative marks are results for a reader that distrusts their writer*: that reader sees the groups apart
  and the prediction unmarked.

= Decisions on pools (made for the maintainer, 2026-12-04)

These follow the maintainer's request to count the members of one family of systems once. Each is open to change by
the maintainer.

+ *A pool counts as one cell does*: a unit of evidence is one lineage in one pool, and a claim takes the strongest ratio
  for and the strongest against within it. The pool is named by its least cell, as a lineage is by its least group, so
  that no pool shares a name with a cell outside it.
+ *Pools join through a shared cell*, for the reason given for lineages: a reading never refuses over one.
+ *A pool is declared by `--cell`, repeated*, as a claim's scope is, and extended by writing the same name again. Its
  event keeps its cells in a register of its own (`members`), because the register `cells` belongs to the claim's
  scope, and giving it a second writer would change its declaration.
+ *The count beside a confidence, and the Beta of the next-cell generality, count pools.* A pool is one system, so it is
  one trial. The claim's scope counts a pool once, so that the tested pools and the scope's pools are the same kind of
  number.
+ *GRADE's units are unchanged*: they are already counted once per lineage, whatever the cells it read.
+ *Pools are results for a reader that distrusts their writer*: that reader sees the cells apart.

= Decisions on goal edges and proposals (made for the maintainer, 2026-12-09)

These follow the open issues on usefulness over a goal graph and on ranked proposals. Each is open to change by the
maintainer.

+ *The goal's tree extends below its named claims by `serve`, apart from `compose`*, so that a mechanism claim gets a
  usefulness without getting a belief from, or lending one to, the claim it serves.
+ *A goal edge adds a share of the parent's usefulness and changes nothing the goal reads.* A weighted mean of the
  parent's delivery with its servers' would make serving a claim count as evidence that the parent is achieved, move
  the goal's value, and let a child be worth more than its parent. The sum is clamped to 1.
+ *A parent's weights sum to at most 1*, so that no claim passes on more than all of its parent's usefulness through
  one edge's share.
+ *A claim on an edge needs no delivery and no point belief*, because the edge never reads either.
+ *A proposal's information uses the movement of an untuned test*, since it is registered before its method is
  tuned on its cell.
+ *The discount is a flag of the reading, not a record*: it is a reader's rate of impatience for the resource, so two
  readers may differ. `json` uses 0.99 per hour.
+ *A proposal's requirements are met by `done` alone.* Registering predictions for it is independent of it.

= Decisions on indirect marks (made for the maintainer, 2026-12-11)

These follow the maintainer's request to discount evidence from a cell that stands in for the claim's, as GRADE does
for indirectness. Each is open to change by the maintainer.

+ *The mark is its own event, `Indirect`, over any record that names a cell*, so a prediction, a reading and a paper are
  marked by one command, and every event stores were written at stays as it is.
+ *The ratio moves one step toward 1, and the steps add to a tuned mark's and a paper's scope's.* The unit is the one
  already in use, and the discount of a neighbouring cell.
+ *Only the pools are taken out; the belief keeps the discounted ratio.* A stand-in cell is evidence about the claim,
  and is no trial of it. So the belief within the cells read moves less, and the tested pools and the next cell, which
  count trials, do not move at all. The alternative, to drop the record from every number, would make a mark the same
  as a withdrawal, which says that a test will never be read.
+ *GRADE takes one `indirectness`, whatever the source*, as it takes one `tuned`.
+ *A second mark is refused, and a mark may follow the outcome*, because a cell either stands in for the claim's or
  does not, and what the cell is does not depend on the result.
+ *Indirect marks are results for a reader that distrusts their writer*: that reader sees the cell as tested.

= Decisions on uninformative marks (made for the maintainer, 2026-12-13)

These follow the second rule for numbers, that a test the rival would pass too has a ratio of 1, applied to a
prediction found blind after its outcome. Each is open to change by the maintainer.

+ *The mark is its own event, `Uninformative`, on a prediction only.* A reading or a paper has no registered rival
  probabilities, and its writer typed its ratio on the coarse scale, so a writer who finds it blind records a ratio of 1.
+ *The ratio becomes exactly 1, and it does so over the tuned and indirect marks.* A test that the rival passes too
  carries no evidence in either direction, so no step toward 1 stops short of it.
+ *The cell is no tested pool, as with `indirect`.* The generality counts trials of the claim in cells of its scope. A
  record that carries no evidence is no trial. The cell is still a cell of the claim's scope, so a later informative
  test there counts.
+ *The rating leaves the prediction out*, so that the claim reads as it does without the outcome; the alternative, to
  keep it in the units and the start, would let a blind test lift a claim's rating.
+ *The outcome and the forecast stay, and the registrant is still scored.* The forecast was made before the run and
  judged by it. Removing it from the score would let a registrant drop a bad forecast by marking it blind. A
  withdrawal does remove it, and is allowed only while there is no outcome.
+ *A second mark is refused, and a mark may follow the outcome*, as with `indirect`, because whether the rival would
  have met the line does not depend on the result.
+ *Uninformative marks are results for a reader that distrusts their writer*: that reader reads the prediction with its
  ratio.

= Decisions on claims about most of a scope (made for the maintainer, 2026-12-23)

They follow from what a failed cell is: one trial, whatever the other cells say. Each is open to change by the
maintainer.

+ *The mark is its own event, `Most`, on a claim tested directly.* A claim's `Claimed` event stays as it is, so every
  store already written reads as before, and a claim that is not marked is read as before. A parent claim has a rule over its parts
  and needs none.
+ *"Most" is more than half.* A bar per claim would be one more number that somebody types. A claim that asks for more says
  so in its cells' lines, which is where a bar is tested.
+ *The shares are taken as evenly likely within each half, and the prior weighs the halves.* The prior is then the
  probability its author wrote, that the claim is true, and a claim with no evidence reads it unchanged.
+ *Only direct, informative evidence counts*, as in the generality: a pool that stands in for the claim's is no draw from
  its scope.
+ *Both numbers come from the one share.* The alternative was to change the belief alone and keep the Beta for the next cell. A claim
  could then read very likely to hold in most cells and unlikely to hold in the next, from the same pools.
+ *A forecast of a test uses the chance that the claim holds in that pool*, not the belief that it holds in most. A
  registrant's score on a marked claim is read so, from the mark on.
+ *Most marks are results for a reader that distrusts their writer*: that reader adds the log ratios.

= Sources

Checked against the primary text here: the IPCC note's likelihood table, confidence qualifiers, and evidence and
agreement terms (Mastrandrea, M. D., et al., 2010, _Guidance Note for Lead Authors of the IPCC Fifth Assessment Report
on Consistent Treatment of Uncertainties_, IPCC); Heuer's eight steps, the two quotations above and his suggestion of
probabilities in the matrix (Heuer, R. J., 1999, _Psychology of Intelligence Analysis_, CIA Center for the Study of
Intelligence, chapter 8); GRADE's four levels, starting points and eight factors (Schünemann, H., et al., eds., 2013,
_GRADE Handbook_, updated October 2013).

From secondary sources only: Gittins, J. C., 1979, "Bandit processes and dynamic allocation indices", _Journal of the
Royal Statistical Society B_ 41, 148--177 (the index of a chain of steps, each worth a reward and a cost); Kass, R. E., and Raftery, A. E., 1995, "Bayes factors", _Journal of the American
Statistical Association_ 90, 773--795 (the bands above); Jeffreys, H., 1961, _Theory of Probability_, third edition;
Mellers, B., et al., 2014, "Psychological strategies for winning a geopolitical forecasting tournament", _Psychological
Science_ 25, 1106--1115; Brier, G. W., 1950, "Verification of forecasts expressed in terms of probability", _Monthly
Weather Review_ 78, 1--3. That the IPCC's sixth assessment kept the fifth's two scales was not checked against its own
guidance here.
