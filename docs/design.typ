// Science as FPL: the design of dialectic. A note for review.
#set document(title: "Science as FPL")
#set page(margin: 2.2cm, numbering: "1")
#set text(size: 10.5pt)
#set par(justify: true)

#show heading.where(level: 1): set block(above: 1.6em, below: 0.8em)
#show table: set text(size: 9.5pt)

#let tbl(..args) = table(stroke: 0.4pt + gray, inset: 5pt, ..args)

#align(center)[
  #text(size: 17pt, weight: "bold")[Science as FPL] \
  #text(fill: gray)[The design of dialectic: a note for review, 2026-11-28]
]

= What this note is for

A research project holds questions, the claims that would answer them, predictions registered before experiments,
and the runs that test them. Most projects keep these as prose. Dialectic keeps them as records, and computes from
them one number per claim, its _surety_, and one number per proposed experiment, its _price_: how much it could change
the answer to a question.

Writing science down as a formula is attractive, and it is easy to get wrong. A formula that rewards the wrong thing
will be optimized like any other objective. So this note works through seven questions before any code is written
beyond a small prototype. Each section gives small invented examples with their numbers, a recommendation, and what
is left to decide. The numbers were computed with the FPL package's `p_mean` (its default slack, $10^(-7)$).

== The running example

A team wants to know: _can a controller for a home heat pump be learned that keeps the home as warm as the stock
thermostat and uses less energy?_ The stock thermostat is the *control*: every claim compares against it.

The team works in two *realms*. Realm 1 is one real house. It cannot be controlled (the weather is what it is), and
every day of experience is one sample, so samples are what binds. Realm 2 is many simulated houses, where anything
can be set (climate, insulation, occupants), so wall clock is what binds. Each claim is about one of four *metrics*,
each measured against the control and never added to another:

- *samples*: the days of experience a learner needs;
- *wall clock*: the hours of computing a learner needs;
- *tokens*: what it costs an agent to write the controller's specification;
- *quality*: comfort and energy, against the stock thermostat.

= The kinds of record

#tbl(
  columns: (auto, 1fr),
  [*Kind*], [*What it holds*],
  [Question], [What the project wants to know, its scope, and the claims that would answer it. A question has a
    usefulness that people set.],
  [Claim], [A statement, its scope (the cells where it is meant to hold), how its parts compose (`all` or `any`),
    its parts (other claims), and its evidence (runs and predictions).],
  [Prediction], [A line written before a run: what will be measured and what result would count as held. It names
    the claims it bears on, and whether it supports a claim or tests a limit of it. It may carry a forecast: the
    probability that it holds. Its outcome is written once: held or failed.],
  [Experiment], [A document (Typst) that registers predictions, names its runs and reports what was read.],
  [Run], [One launch: the command, the commit, the machine, its seed group, the experiment, and the hashes of its
    outputs (records, curves, checkpoints, videos). The outputs live outside the store, named by their SHA-256.],
)

A *cell* is one point on the axes a scope ranges over: here a climate, a house type, a realm. A claim's scope is a
set of cells. The words "reliably" and "possibly" name the two ways a claim can range over its cells: it holds in
every cell (an "and") or in some cell (an "or").

= Question 1: what a surety means

There are two honest readings.

*A fulfillment.* The surety says how fully a claim is established within its scope: 1 is "established as well as
this project establishes anything", 0 is "nothing supports it". FPL composes fulfillments with power means. An "and"
of several parts is their power mean with exponent $p <= 0$; at $p = -infinity$ it is the minimum, so a claim is only
as established as its weakest part. An "or" is $1 - M_p (1 - x)$, which at $p = -infinity$ is the maximum.

*A probability.* The surety is the probability that the claim is true within its scope. Then an "and" of independent
parts is a product, an "or" of independent parts is $1 - product (1 - x_i)$, and evidence updates a prior by Bayes'
rule.

The same facts read differently under the two:

#tbl(
  columns: (1.6fr, auto, auto, auto, auto, auto),
  align: (left, right, right, right, right, right),
  [*Case*], [*min*], [*$p = -4$*], [*$p = 0$*], [*$p = 1$*], [*product*],
  [Saves energy in three climates: 0.8, 0.8, and 0.35 (one run)], [0.350], [0.453], [0.607], [0.650], [0.224],
  [A question resting on four parts at 0.8], [0.800], [0.800], [0.800], [0.800], [0.410],
  [The same, with one part refined into two parts at 0.8], [0.800], [0.800], [0.800], [0.800], [0.328],
)

#tbl(
  columns: (1.6fr, auto, auto, auto),
  align: (left, right, right, right),
  [*An "or" of mechanisms*], [*max*], [*Or, $p = 0$*], [*independent "or"*],
  [Pre-heating 0.5, fewer cycles 0.3, cooler water 0.3], [0.500], [0.374], [0.755],
  [The same, with five guesses at 0.2 added], [0.500], [0.270], [0.920],
)

#tbl(
  columns: (1.6fr, auto, auto, auto, auto),
  align: (left, right, right, right, right),
  [*Agreeing independent units, prior 0.5, likelihood ratio 3 each*], [*1*], [*2*], [*3*], [*8*],
  [Probability by Bayes' rule], [0.750], [0.900], [0.964], [0.9998],
  [An example calibration of the units into a fulfillment], [0.35], [0.60], [0.80], [0.90],
)

What the numbers show:

- *Depth.* Under the product, a question's surety falls every time someone refines a claim into finer parts, though
  nothing new was learned: 0.410 becomes 0.328. Under a fulfillment it does not move. The product is right only if
  each part's number is a calibrated probability and the parts are independent. A project's parts share code,
  machines and runs, and the numbers people write are grades, not calibrated probabilities.
- *Guesses.* An independent "or" climbs toward 1 as guesses are added (0.755 to 0.920). The maximum stays at the best
  mechanism's 0.5. A list of guesses is only as sure as its best guess.
- *Repetition.* Bayes' rule takes eight agreeing seeds to 0.9998. More seeds shrink the statistical error but not the
  systematic one: a scorer that reads the wrong frame is wrong in every seed. A calibration that saturates (0.9 here)
  says how much any amount of repetition can establish.
- *The cost of the fulfillment reading.* Four parts at 0.8 read as 0.8 under the minimum. If all four must be true
  and each fails one time in five, independently, the chance that all hold is 0.41. The fulfillment does not say
  that. It says "the weakest part is established to grade 0.8", a statement about evidence, not about odds.

*Recommendation.* Read a surety as a fulfillment, and compose evidence at FPL's extremes: "all" at
$p = -infinity$ (the minimum) and "any" at $p = -infinity$ in the dual (the maximum). Both are idempotent, so a part
counted twice changes nothing (question 4), and padding a claim with easy parts changes nothing (question 7). Keep
probabilities where they belong: on a prediction's forecast, the probability that it holds, which is a bet that can
be scored (by its Brier score) when the outcome is read. Then measure what a grade means: of the claims graded 0.8,
how many survive a replication? That rate, recorded over time, gives each grade an empirical probability without
multiplying grades through the tree.

== The surety ladder is a composition

A project that grades claims by hand usually has a ladder: one run is about 0.35, two agreeing seeds 0.6, three or
more seeds on two cells 0.8, and a claim measured on one cell stays at 0.6 however many seeds it has. That ladder is
not a power mean of cells: two cells at 0.6 each have a minimum of 0.6, not 0.8. It is a minimum of two things:

- each tested cell, graded by its independent units (1: 0.35, 2: 0.6, 3: 0.8, 4 or more: 0.9);
- a term for the untested rest of the scope, graded by how many distinct cells were tested (1: 0.6, 2: 0.8,
  3 or more: 0.9). A claim whose scope is exactly the tested cells has no such term.

#tbl(
  columns: (1.6fr, auto, auto),
  align: (left, left, right),
  [*Evidence*], [*Composition*], [*Surety*],
  [One run on one cell], [min(0.35, 0.6)], [0.35],
  [Two seeds on one cell], [min(0.6, 0.6)], [0.6],
  [Eight seeds on one cell], [min(0.9, 0.6)], [0.6],
  [Three seeds on each of two cells], [min(0.8, 0.8, 0.8)], [0.8],
)

So a hand ladder of this shape can be written as a calibration rule for the leaves and a minimum above them.

*Left to decide.* Fulfillment or probability. The note recommends the fulfillment, with forecasts as the only
probabilities.

= Question 2: scope composes

A run supports a claim only where their scopes overlap. Each edge of the tree says how the parent ranges over the
child's cells: "reliably" (an "and" over the cells) or "possibly" (an "or").

Take _the learned controller saves energy in every climate_, over the cells mild, cold and hot, in realm 2. Mild and
cold each have four agreeing seeds (0.9). Hot was never tried.

#tbl(
  columns: (1.6fr, auto),
  align: (left, right),
  [*How the untested hot climate reads*], [*Surety*],
  [As no value (Prodrome's `Absent`, the identity of a conjunction)], [0.9],
  [As the rule for untested ground (two cells tested: 0.8)], [0.8],
  [As 0], [0.0],
  [The claim restated for mild and cold only: a narrower claim], [0.9],
  [_In some climate_ ("possibly", the maximum)], [0.9],
)

The first row is wrong: it calls the claim established in a climate nobody tried. No value is right for a cell
_outside_ a claim's scope, where the claim says nothing. Inside the scope, an untested cell must read as low.
Prodrome's `Absent` is the identity of composition, so dialectic must never write it for a cell inside a scope.

*Realms.* A result in realm 2 supports a claim in realm 1 only through a claim of its own: _the simulated houses
predict the real one_. If the realm-2 claim is at 0.9 and the transfer claim at 0.5, the realm-1 claim is at most
min(0.9, 0.5) = 0.5. The transfer is a claim with evidence like any other, not an assumption hidden in an edge.

*Metrics.* A question asks about some of the four metrics. Each metric is its own claim against the control. The
question is an "and" over the metrics it asks about; a metric it does not ask about is outside its scope. Metrics
are never added: a learner that is twice as fast and half as good is not "level".

= Question 3: two flows

Surety flows up: each claim's surety is computed from its parts. Usefulness flows down: a part is useful to the
degree that the question's surety depends on it. The price of an experiment is how much it could move the question.

Take a question with usefulness 0.9 that rests on three claims: saves energy (0.8), trains in under an hour (0.4),
and needs under thirty real days (0.6). Two experiments are proposed:

- E#sub[a] tests the hour claim. Its forecast is 0.5. If it holds the claim rises to 0.6; if it fails, to 0.1.
- E#sub[b] tests the energy claim. Its forecast is 0.8. If it holds the claim rises to 0.9; if it fails, to 0.2.

#tbl(
  columns: (1fr, auto, auto, auto, auto),
  align: (left, right, right, right, right),
  [*Exponent of the "and"*], [*Question now*], [*E#sub[a]: held, failed*], [*E#sub[b]: held, failed*],
  [*Gradient (energy, hour, days)*],
  [$-infinity$ (min)], [0.400], [0.600, 0.100], [0.400, 0.200], [0, 1, 0],
  [$-4$], [0.497], [0.640, 0.132], [0.499, 0.259], [0.031, 0.986, 0.130],
  [$0$], [0.577], [0.660, 0.363], [0.600, 0.363], [0.240, 0.481, 0.320],
  [product (probability)], [0.192], [0.288, 0.048], [0.216, 0.048], [],
)

The gradient of the minimum gives all the usefulness to the weakest part and none to the others, so E#sub[b] would
look worthless. But E#sub[b] can fail, and then the energy claim becomes the weakest. A what-if over the outcomes sees
that; the gradient does not. So the price of an experiment is the expected movement of the question, with the
prediction's forecast as the probability of each outcome:

$ "movement"(e) = q dot |Q_"held" - Q| + (1 - q) dot |Q_"failed" - Q| $

Under the minimum, E#sub[a] moves the question by $0.5 dot 0.2 + 0.5 dot 0.3 = 0.25$ and E#sub[b] by
$0.8 dot 0 + 0.2 dot 0.2 = 0.04$. Priced as a Prodrome price, where low is urgent, $1 - u dot "movement"$ gives
E#sub[a] 0.775 and E#sub[b] 0.964: test the hour claim first.

The forecast is the one place the recommendation uses a probability, and it is a bet the outcome scores. Without a
forecast the movement can only be the swing $|Q_"held" - Q_"failed"|$ (0.5 and 0.2 here), which ranks the same in
this example but treats a nearly certain outcome like a coin toss.

The price says how much an experiment could teach, not what it costs. Cost (samples, wall clock, tokens) is the
project's to weigh beside the price, metric by metric, as the realms already require.

= Question 4: no double counting

A leaf of the tree is a run, or a population of runs, named by its hash. Two claims that rest on the same run point
at the same leaf, so the tree is a directed acyclic graph and the run is read once.

Two things still count one piece of evidence twice:

- *The same leaf under two siblings.* One population supports two mechanisms, pre-heating and fewer cycles, at 0.6
  each. An independent "or" makes the pair 0.84, though only one run exists. The maximum gives 0.6. Under a finite
  exponent the shared leaf is weighted twice: an "and" at $p = 0$ over (0.9, 0.9, 0.4), where both 0.9s are the same
  run, gives 0.687 against 0.600 once deduplicated; at $p = -4$, 0.517 against 0.471. The minimum gives 0.4 either way.
- *Correlated samples.* Eight learners in one population that share their data move together: they are one sample.
  Counted as eight units the example calibration gives 0.9; counted as one, 0.35. A run record therefore names its
  *seed group*, and the calibration counts groups, not learners or plots.

So the leaf rule counts independent units, and the composition above the leaves is idempotent (minimum and
maximum). A finite exponent belongs only where a person states a trade-off on purpose, and then the parts must not
share leaves.

= Question 5: a failure does not average away

Seven runs agree with a claim at 0.8 and one registered prediction fails decisively (0.1). Averaged, the failure
nearly vanishes:

#tbl(
  columns: (1fr, auto, auto, auto, auto),
  align: (left, right, right, right, right),
  [], [*$p = 1$*], [*$p = 0$*], [*$p = -4$*], [*min*],
  [Seven at 0.8 and one at 0.1], [0.713], [0.617], [0.168], [0.100],
)

So a failed prediction enters as a "not" on its claim: the claim within the prediction's scope is
$min("support", 1 - f)$, where $f$ is the failure's strength. The strength comes from a rule, as a leaf's surety
does. For example: a result that missed its line but not significantly has $f = 0.5$, a ceiling of 0.5; one that
missed it significantly, over three or more units, has $f = 0.9$, a ceiling of 0.1.

Three details keep this honest:

- *Scope.* A failure caps the cells it was measured on. If the saves-energy claim fails in the cold climate, the
  claim over every climate is capped ("reliably" takes the minimum), and the claim _in some climate_ is not
  (the maximum still sees mild).
- *Direction.* A prediction that tests a limit of a claim (_below 10 days of data it stops saving energy_) supports
  the claim when it fails. A prediction says which it does.
- *Cause.* When the cause of a failure is measured and lies elsewhere (a broken scorer, a setting outside the claim's
  conditions), the failure moves to the claim it bears on, with a recorded reason. Moving it is a write that people
  read, never a silent edit.

A claim with a failure inside its scope stays capped until someone restates it. Restating writes a new, narrower
claim that supersedes the old one; the old claim and its failure stay in the store. The question keeps the scope it
asked about, so if the narrower claim no longer covers it, the gap shows at the question.

= Question 6: who sets the numbers

- *Leaves, by rule.* A named, versioned rule turns evidence into a surety, as FPL's calibration turns a measurement
  into a fulfillment: from a few landmarks (the example ladder above), not from a guess. The leaf records the rule's
  version, so a change of rule shows as a change of number with a cause.
- *Interior, by composition.* Nobody types an interior surety.
- *People, by a recorded override.* A person may bound a number with a reason, for example "at most 0.2: the one run
  used a scorer later found wrong". The reading shows both: 0.2, bound by that person for that reason, and 0.35
  computed. A bound, not a replacement, so later evidence still shows in the computed value.
- *Agents, untrusted until bound.* An agent may register predictions, propose claims, read outcomes and suggest
  overrides. Prodrome keeps an untrusted writer's events as claims: stored, shown beside the confirmed reading, and
  changing nothing until a trusted person's write binds them. A prediction an agent registers still proves its time:
  its object, named by its hash, exists in the history before the run's record does, whoever binds it later.

= Question 7: Goodhart

A tree that prices experiments invites running whatever moves the number. The moves, and what stops each:

#tbl(
  columns: (1fr, 1.4fr),
  [*Move*], [*What stops it*],
  [Pad a claim with easy, sure parts], [Idempotent composition. An "and" at $p = 0$ over (0.4, 0.9) is 0.600; add four
    easy parts at 0.9 and it is 0.765. At $p = -1$: 0.554 to 0.720; at $p = -4$: 0.471 to 0.577. The minimum stays at
    0.400.],
  [Add seeds to the strong cell], [A leaf rule that saturates, and a term for the untested scope: the eighth seed on
    one cell moves nothing.],
  [Register predictions that cannot fail], [Credit by risk: a held prediction counts as a unit only to the degree that
    it could have failed, for example $min(1, 2(1 - q))$ of a unit at forecast $q$. A forecast is scored by its
    outcome, so a forecaster who claims risk that is not there loses calibration.],
  [Narrow a claim's scope to escape a failure], [The old claim keeps its failure, and the question keeps its scope: the
    gap shows at the question.],
  [Split a claim to raise the top], [Under the minimum, splitting cannot raise a claim unless the new parts are graded
    higher, and grades come from rules.],
)

Then calibrate the tree as one calibrates a specification. Before trusting the tree's ranking, write down a few
states of a project that a person can rank: everything replicated on two cells; one strong cell; contradicted on
one cell; nothing run. Compute each, and check that the order matches the person's. Afterwards, keep auditing: the
replication rate of each grade (question 1) and the Brier score of each forecaster. A tree whose 0.8 claims replicate
half the time is inflated, whatever its prices say.

= Stores and kinds

Each kind is a Prodrome store with a declared schema. Content is Typst. Unlike a store whose content comes from
outside (mail, which must be read in a closed world), these documents are written by the project and its agents, so
they may use Typst's HTML export: a run's video beside the number it backs, or an interactive plot of its curves.

#tbl(
  columns: (auto, 1fr),
  [*Store*], [*Registers*],
  [Questions], [statement (Typst), scope, usefulness (a number people set), claims (references), state (open,
    answered, dropped).],
  [Claims], [statement (Typst), scope (cells), rule (`all` or `any`) and exponent, parts (references to claims),
    evidence (references to runs and predictions), overrides (bound, reason, actor), superseded-by. The surety is
    computed, not stored as truth; a store may cache it as a price.],
  [Predictions], [text (written once), claims with a direction (supports or limits), scope, forecast, line, and a
    phase that only climbs: registered, then held or failed. Held and failed are incomparable, so two outcomes
    written apart read as a conflict, never as a winner. Strength of a failure, by rule.],
  [Experiments], [the document (Typst, revised as results land), its predictions and its runs. Its tables are computed
    from the runs' records, so a number in the text can be traced and re-rendered.],
  [Runs], [a record at launch (command, commit, machine, seed group, experiment, the predictions store's tip) and
    one at the end (exit, wall time, the SHA-256 of each output). The outputs live in a directory named by hash,
    replicated by plain copies; the store holds names only.],
)

"Registered before the run" is a fact of the history: the run's record names the predictions store's tip at launch,
and the tip names every prediction that existed then.

= Prodrome and suzatary-core

suzatary-core is the heaviest user of Prodrome, and dialectic can rely on its components now and move with them when
they move into Prodrome.

#tbl(
  columns: (auto, 1fr),
  [*Need*], [*Where it exists*],
  [Stores declared once], [suzatary-core's `stores!` table: one row per store, with its tier (pushed, local, cache),
    its files and its writer. Dialectic's five stores are five rows.],
  [Typed events], [suzatary-core's headed events (`Event<Said>`): a decision is `Decided`, `Revised`, `Withdrawn`,
    `Governs`. A claim's events have the same shape: stated, revised, superseded, scoped.],
  [A lifecycle that only climbs], [The inbox's `Phase`, an inflationary register whose settled phases are pairwise
    incomparable. A prediction's phase is the same construction.],
  [Links], [`Ref` and `RefIn` in a price; suzatary-core's text references (`todo:`, `mail:<hash>`), parsed and
    printed by one pair of functions. Dialectic adds `claim:`, `prediction:` and `run:<hash>`.],
  [Blobs by hash], [suzatary-core's attachments, named by SHA-256, with only the name in the event.],
  [Pages], [`prodrome pages` in suzatary-core: a store drawn as static Typst pages at one instant.],
  [Untrusted writers], [Prodrome's standing: an event `Claims` or `Binds`, and both readings are kept.],
)

Prodrome's own roadmap (its `roadmap-data` branch, read 2026-11-28) already holds most of what dialectic needs:

- *gh-127*, a kernel of constructs with definitions stored by hash. Its worked case is a claim's price,
  `Or(s, not u)`, priced in the store rather than computed outside it. It names the missing complement (`Conj` is
  the power mean; nothing negates), which dialectic needs for "or" at its maximum and for failures.
- *gh-125*, a loop of references must be repairable. A claim tree can loop by mistake (A rests on B, B on A); a
  loop must be refused where it is read and repairable by a write.
- *gh-114* (the command line prices a todo by another), *gh-115* (JSON output), *gh-83* (store primitives programs
  keep writing), *gh-91* (one viewer over several stores), *lazy-content-by-hash* (blobs fetched by hash) and
  *revise-item-text* (a new content record replaces the old text).

Beyond that roadmap, dialectic needs two things. Neither should become an issue until the prototype shows it:

+ *A call whose arguments are read from registers.* Under gh-127, new evidence is "the same definition with new
  arguments", so the host still writes a new call each time a surety moves. An argument that reads the entity's own
  register (its surety, its failures) would let the price follow the record. This is a question for gh-127's design,
  not a new issue.
+ *Prices on declared schemas.* A declared schema has no price today (design-register-types §4). Claims and
  predictions need one, to be listed most urgent first.

One thing needs no change in Prodrome: `Absent` stays the identity of composition, and dialectic writes an explicit
value for an untested cell inside a scope (question 2).

= A staged plan

+ *Decide.* This note, and worked examples on a real project's ledger. The maintainer decides the open questions below.
+ *The reader.* The prototype here reads a claim tree from TOML and computes sureties with the FPL package. Next: the
  leaf rule as a plugin (units, untested scope, failure strength), the expected movement of an experiment, and laws
  for each (a failure caps its claim; a shared run counts once; sureties stay in [0, 1]).
+ *A first user.* A project computes its sureties with dialectic beside the ones it sets by hand, for a few weeks.
  Each disagreement is read and either changes a rule or a hand number. The disagreements are the calibration's
  worked cases.
+ *Records in Prodrome.* Declared schemas for the five kinds, on Prodrome 0.10; the host computes prices and writes
  them as constants with the computation in the note. Run records carry their outputs' hashes.
+ *Prices in the store.* When gh-127 and gh-125 land, a claim's price becomes a term in the store and the host stops
  writing numbers.
+ *Pages.* The site is the stores drawn at an instant, with each experiment's runs, plots and videos by hash.
+ *Audit.* Replication rates per grade and forecast scores, reported beside the tree.

= Decisions left for the maintainer

+ What a surety means: a fulfillment (recommended) or a probability.
+ The exponents on evidence edges: the minimum and maximum (recommended), or a soft $p$ such as $-4$, which keeps a
  gradient for the second-weakest part but lets padding and shared leaves count.
+ What an untested cell inside a scope reads as: 0, or a rule for untested ground as in the ladder above.
+ The rule for a failure's strength, and whether every prediction must say if it supports a claim or tests a limit.
+ Whether predictions carry forecasts, who writes them, and whether held predictions are credited by risk.
+ Whether an override is a bound (recommended) or a replacement.
+ The repository's licence.
+ Whether the reader stays in Python on the FPL package, or moves to Rust when prices move into Prodrome.
