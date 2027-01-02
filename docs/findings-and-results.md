# Findings and results

This note designs three things that dialectic lacks, and each has one word:

- A **result** is what came out: a run that ended, well or not, with the numbers measured on what it made.
- A **finding** is one thing that we learned from results: one statement that rests on at least one claim, with the picture
  that shows it.
- A **micropaper** is a short story that tells somebody what we found: a question, findings in an order that makes sense,
  the words that join them, and what we do not know yet.

They are one design, because the picture of a finding is a view of results, and a micropaper is made of findings.

They come in two steps. The first is the end of a run, the measurements, their commands and the list of the runs that are
going. The second is views, findings and micropapers, with their page. Each section says which step it belongs to, where that matters. The
command that moves old files (`dialectic take`) comes after both.

## What each thing means

A store is a finite set of facts, `S`. A reading looks at the facts dated at or before an instant and written by writers that
the reader trusts. Everything below is a function of that set, so the order in which facts arrived cannot matter.

| Thing | Meaning |
|---|---|
| The end of a run | A partial function from runs to `{lost < well < failed}`. Its value is the greatest end that `S` holds for the run. A run outside its domain is going. |
| A measurement | A fact "this quantity, on this thing, came out as this number in this unit for this run". The measurements that stand are those that no other measurement in `S` replaces. Among them, a run, a quantity and a thing have at most one number. |
| A view | A function from `S` to a drawing. It reads the measurements that it names, what has replaced them, and their runs, and nothing else. |
| A finding | A statement, the claims of `S` that it rests on, and one picture. It asserts nothing of its own: what it says is true as far as its claims are believed. |
| A micropaper | A question, then findings of `S` with words between them. The words assert nothing. Its claims are those of its findings. |

**The ends are a chain, ordered by what was seen.** `lost` says that nobody saw the run end. `well` says that somebody saw it
end as it should. `failed` says that somebody found what broke. So ends join by taking the greatest: `end(S ∪ T) =
max(end(S), end(T))`. Two writers who did not see each other cannot make a contradiction, and a run is always exactly one of
going, ended well and ended badly.

**Replacing is superseding.** Prodrome already has the idea: a write stands until a later write that has seen it. A
correction is such a write, and it names what it has seen. The name of an object is the hash of its bytes, so a correction can
name only what existed before it, and corrections cannot loop.

### The questions we asked of it

- *Is it one existing idea with another name?* The end of a run is a register that only climbs, as the phase of a prediction
  is. A correction is Prodrome's superseding write. A finding looks like a claim, but it has no belief of its own, so it is a
  view with a sentence and not a third kind of claim. A micropaper is a list of findings and words.
  What is new is the measurement: dialectic had no number with a unit.
- *Does it compose with itself?* Two stores join, and so do their ends and measurements, by the equation above. A finding does
  not contain findings. A larger finding rests on a claim composed of others (`compose`), which already says how the parts
  bear on the whole. A later micropaper builds on an earlier one by naming the same findings.
- *Is a list of steps with a walker in two places hiding a language?* A drawing could become one: the command line and the page
  would each walk a view. So one function in the library turns a view into a `Drawing`, and the page and the command line only
  print that value.
- *Which invalid value can still be written?* See "What the types do not stop".

## The records

### The first step: results

```rust
/// How a run ended, each saying more than the one before. A run without an end is going.
enum End { Lost(Said), Well, Failed(Said) }

struct Measure { quantity: Said, value: Real, unit: Said, on: Said }

Record::End(End)                                 // the event `Ended`
Record::Measurement { of: Measure, replaces: Vec<Hash> }   // the event `Measured`
```

`Said` is a text that is not blank, and `Real` is Prodrome's finite number. So an end without its reason, a number that is not
a number and a measurement without its unit are not values of these types. A number without a unit has the unit `1`. A run
that diverged has no measurement of its loss: it failed, and its end says why.

A reading gives each run its state and the measurements that stand:

```rust
enum State { Going, Ended { end: End, written: Written } }
struct Measurement { of: Measure, object: Hash, written: Written, replaces: Vec<Measurement> }
```

Both are events of their own, so every store already written stays readable. They name no new kind of thing: both speak of a
run. A reader who does not trust a writer reads neither the ends nor the measurements of that writer, because both are results.

The commands:

```console
$ dialectic end RUN well
$ dialectic end RUN failed --why TEXT
$ dialectic end RUN lost --why TEXT
$ dialectic measure RUN --name TEXT --value X --unit TEXT --on TEXT [--replaces NAME]
$ dialectic runs
$ dialectic context RUN
```

`--replaces NAME` finds the measurement of that name that stands on the run, and the record names its object. `runs` lists the
runs that are going, the longest first, because of two runs that nobody ended the older one is the likelier to be dead.

### The second step: views, findings and micropapers

```rust
enum View {
    /// "The controller used 0.86 of the thermostat's energy": words, the number, words.
    Number { before: String, of: Named, after: String },
    /// One bar for each measurement, all of one quantity in one unit and none below 0.
    Bars(NonEmpty<Bar>),
}
struct Bar { label: Said, of: Named }
/// A measurement that a view names, as it was written.
struct Named { run: String, of: Measure, written: Written }

/// A silent film that a run made. Its bytes stay outside the store.
struct Film { sha256: Hash, bytes: NonZeroU64, wide: NonZeroU16, high: NonZeroU16, shows: Said }

enum Picture { View(View), Film { run: String, film: Film } }

struct Finding {
    says: Said,                 // the statement, in a sentence or two
    claims: NonEmpty<String>,   // by their names in the store, each once
    picture: Picture,
    written: Written,
}
/// A section that only tells: how it was done, what comes next. It rests on no claim.
struct Telling { heading: Said, words: Said, pictures: Vec<Picture>, written: Written }

struct Micropaper {
    title: Said,
    asks: Said,                              // the question it answers
    opening: Vec<Telling>,                   // what stands before the first finding
    findings: NonEmpty<(Finding, Vec<Telling>)>, // each with what is told after it
    builds_on: Vec<Said>,                    // the work of others, as a reader would look it up
    written: Written,
}
```

*A finding and a telling section are two types.* With one type and a list of claims that may be empty, a writer who forgets
the claim writes a statement that rests on nothing, and no check can tell it from a section that only tells. With two types
that value cannot be written. What remains is a telling section whose words state something. Words are a person's, and
nothing stops that.

*The claims of a micropaper* are the claims of its findings. Nobody writes them a second time. A micropaper has at least one
finding, so the type of the reading has no value for one without.

*The names.* A `Paper` in the schema is a paper by somebody else, so ours is a micropaper, in the code, the commands and on
the page. The work that a micropaper builds on is a line of text. A `Paper` is evidence on one claim with a ratio, and most of
what a page cites is not.

*What it is stored as.* The declared types hold no record inside a record. So each view, film, finding, telling section and
micropaper is an event, and one names another by its object:

| Event | Of | What it holds |
|---|---|---|
| `Quoted` | a finding's name | `before`, the object of a measurement, `after` |
| `Charted` | a finding's name | a list of labels and a list of the objects of measurements, of one length |
| `Filmed` | a run | `sha256`, `bytes`, `wide`, `high`, `shows` |
| `Found` | a finding | `finds`, its claims, the object of its picture |
| `Explained` | a micropaper | `heading`, `words`, the objects of its views and films |
| `Micropaper` | a micropaper | `title`, `asks`, the objects of its findings and telling sections in order, what it builds on |

A micropaper names a finding by its object, as a finding names a view. So two micropapers can hold one finding, which is one
object, and a finding that is written again does not change a story that named the earlier one. A later version of a
micropaper is another `Micropaper` under the same name, written by somebody who has seen the earlier one, and it takes its
place. Two written apart are a conflict, as for a claim. A film is a result, so a reader who does not trust its writer does
not see it. A view, a finding, a telling section and a micropaper are statements, and bind whoever wrote them.

*Why these forms.* A number in a sentence replaces the numbers that people type into pages by hand. Bars compare runs. Each
form is an ordinary function of its measurements. An event that was written stays for ever, so a form is in the schema only
once the page can draw it. A curve is not there: the catalogue has no part for one (`docs/what-was-missing.md`). We add the
event when the part is there.

*One function.* `finding::draw` turns a picture and a reading's runs into a `Drawing`. The page and `dialectic context` only
print that value.

*A measurement that a view names and that was corrected* is drawn with the number that stands, and the section that shows it
then counts as touched by newer evidence. A view's checks read the measurements as they were written, which never change, so a
correction cannot make an accepted view unreadable. If a correction leaves the bars in two units, or one below 0, the drawing
gives the numbers without bars and says why.

*A reading that lacks a number.* A view can name a measurement that a reading does not hold: one dated after the instant, or
one by a writer whom the reader does not trust. The drawing then says that the picture names what is not read here, and the
rest of the micropaper stands.

The commands. Each prints the name of the object that it wrote, and a later command names that object:

```console
$ dialectic film RUN FILE --size WIDExHIGH --shows TEXT
$ dialectic number FINDING --of RUN --name TEXT [--on TEXT] --before TEXT --after TEXT
$ dialectic bars FINDING --name TEXT [--on TEXT] --bar LABEL=RUN...
$ dialectic finding FINDING --says TEXT --claim CLAIM... --picture OBJECT
$ dialectic part MICROPAPER --heading TEXT --words TEXT [--picture OBJECT...]
$ dialectic micropaper MICROPAPER --title TEXT --asks TEXT --section OBJECT... [--builds-on TEXT...]
$ dialectic context MICROPAPER
```

*One story with two findings.* The worked example (`examples/heat_pump.console`) has this micropaper. Each finding rests on
its own claim, so a reader sees which of them each picture shows:

| In order | What it is | Says | Rests on | Picture |
|---|---|---|---|---|
| 1 | finding `less_energy` | It used 0.86 of the thermostat's energy on seven mild test days. | `saves_energy` | bars |
| 2 | telling | How we compared | | a number |
| 3 | finding `warm_at_night` | In the real house the room stayed in the comfort band through the night. | `keeps_warm` | a film |
| 4 | telling | What we do not know yet | | |

### What is derived and never stored

| What | From |
|---|---|
| which predictions held | their outcomes, as today |
| how strongly a claim is believed | its prior and its evidence, as today |
| which runs are going | launched, and no end read |
| which measurements stand | no other measurement names them in `replaces` |
| the claims of a micropaper | the claims of its findings |
| when a finding was last touched | the latest date among the evidence that has come out on its claims and on their parts (an open or a withdrawn test is none), and the corrections of what its picture names |
| whether a finding is older than its evidence | that date is after the finding's own |
| what a claim under a finding was believed when it was written | a reading of the same store at the finding's own instant |
| whether that belief has moved | the two beliefs do not read the same in words and two decimals |
| how many findings of a micropaper that touches | a count of those with a belief that has moved |

## The laws

Each law is a test. The first step holds the first four, and the second step the others.

1. A run is exactly one of going, ended well and ended badly. Ends written apart and joined in any order read as the greatest.
2. In one store an end never goes back to one that says less.
3. A measurement never changes. A corrected one names what it replaces, an earlier instant reads the number as it stood, and a
   second number that replaces nothing is refused.
4. What is said of a run reads the same in whatever order it was written, and moves no belief.
5. A view depends only on the records it names: its drawing from `S` equals its drawing from the measurements it names, what
   replaced them, and their runs.
6. Records added in another order give the same page.
7. A finding with no claim, or with one that the store lacks, cannot be written, and neither can a micropaper with no finding.

## What the types do not stop

Some invalid values can be written by another program or by joining two copies of a store. The reading refuses them and names
the record, as it does for every other record:

- an end or a measurement of a run that nobody launched, or dated before its launch;
- a good end that carries a reason, or a bad one without it (the event has one text for the reason);
- a measurement that replaces something that is not a measurement of its run;
- one quantity with two numbers on one thing. This happens when two copies of a store correct one number apart. A measurement
  that replaces both settles it.

Nothing stops the following, and we accept it:

- *A wrong number or a misspelt quantity.* A correction may change any of the four fields.
- *A number on the wrong run.* A correction stays with its run, so the wrong run keeps a number that is not its own until
  somebody replaces it with the right one.
- *Words that disagree with the numbers.* The words before and after a number, and the sentences of a finding and of a
  micropaper, are a person's. Only the numbers come from the store.
- *A film that is not what its record says.* The page checks no bytes, so a file at `things/SHA256` that holds something else
  is played. A person checks it with `sha256sum`.
- *Progress written as measurements.* A measurement on a run that is going is allowed, because some runs last for months and
  we measure them on the way. A number that is old an hour later does not belong in a store, where every record stays.
- *A run called lost too early.* See below.

## A run whose machine died

The program that runs a command sees it stop, so it writes `well` or `failed`. When a machine dies, that program dies too. The
program that watches the machines then writes `lost`, under its own actor name, with what it saw last: "the machine has not
answered since 11:40".

On a page the two read differently: "It failed: out of memory" and "It was lost, and nobody saw it end: the machine has not
answered since 11:40". Under a prediction that several runs test, the run's name stands in place of "It". A failure is
something to understand. A loss is something to run again.

The watcher can be wrong: the machine was cut off, comes back, and its run ends well. The order of the ends allows this. `well`
is above `lost`, so the run writes its own end over the watcher's, and no other order of events gives another answer.

*How far a run has got* comes from the program that watches the machines, and never from the store. A page of dialectic says that
a run is going, who launched it and when. An application that knows more shows it beside the run, by the run's name.

*Runs that were launched before there were ends* all read as going. The people of that project write their ends once. Where
nobody knows how a run ended, `lost` says so.

## Large things

A film stays outside the store. The store holds the SHA-256 of its bytes, how many bytes there are, its shape, and a
sentence that says what it shows. The page looks for it beside the store, at `things/SHA256`. Nothing else large is in the
schema. The page cannot show a picture in a file, because the catalogue has no part for one, and it shows no long curve or
saved model.

When the film is not there, its place on the page keeps its shape, and says in words what would be there: "This film did not
load: The attic over one night. It is 4 MB, run hour-2 made it, and its SHA-256 is 3f9a0c1d 77e2…", with all 64 digits in
groups of eight. The finding
stays readable, and a person who holds the file can check that it is the right one.

The command line records a film and copies no file. The person who ran `dialectic film` puts the file at `things/SHA256`
beside the store. `nix run ./page#carry` copies that directory with the page.

## How many runs a store can hold

We made stores of runs with ten measurements each, beside 300 claims in 2,000 objects. A run is then about twelve objects: its
launch, its ten measurements and its end. Every time is the median of five, in seconds, except as noted.

| Runs | Objects | Open and list (`runs`) | Add a measurement | Draw the page, work alone | Draw the page, in a browser |
|---:|---:|---:|---:|---:|---:|
| 300 | 5,570 | 0.11 | 0.16 | 0.10 | 4.5 (0.9 carried) |
| 3,000 | 37,700 | 0.69 | 1.1 | 0.5 | refused |
| 10,000 | 121,000 | 3.0 | 4.3 | 1.7 | refused |

The machine has four cores of an Intel Xeon at 2.1 GHz, 16 GB of memory, ext4 on a virtual disk, and Linux 6.18. The files
were in the disk cache. "Work alone" is the page's own code, compiled for the machine: it reads the objects and draws the first
page. We ran it twice and left out the time to load them. "In a browser" is Chromium 1280 wide, from the address to the first list, the median
of three, with the store served by the same machine. `cargo run --release -p dialectic --example generated -- DIR RUNS`
makes the stores.

What the numbers say:

- **The command line is felt from about 4,000 runs**, if we take a second as felt. Adding a record is felt from about 2,600.
  The time grows with the number of objects, at about 20 microseconds for each.
- **The page is felt much earlier, and stops at about 1,500 runs.** It makes one request for each object, and Prosopon's fetch
  refuses a store of more than 20,000. A store of 1,400 runs (18,660 objects) took 15 seconds. The same store carried inside the
  page (`nix run ./page#carry`) took 1.9 seconds, so nearly all of the time is in the requests.
- **The disk holds more than the bytes.** The 121,000 objects are 45 MB of text and 496 MB of blocks.

*What findings add.* A reading says for each finding of a micropaper what its claims were believed when it was written. So
it reads the store once more for each such finding, at that finding's instant. These readings share one fold of the objects,
and build only what a belief is computed from: no run, finding or micropaper. We measured stores with one micropaper of 20
findings, each written at an instant of its own after every other record, which is the slowest case. The times are the median
of five, in seconds, on four cores of an Intel Xeon at 2.6 GHz with 16 GB of memory.

| Runs | Objects without findings | Open and list, 0 / 1 / 20 findings | Draw the page, work alone, 0 / 1 / 20 findings |
|---:|---:|---:|---:|
| 300 | 5,570 | 0.10 / 0.11 / 0.27 | 0.07 / 0.08 / 0.24 |
| 1,400 | 18,660 | 0.32 / 0.34 / 0.55 | 0.20 / 0.21 / 0.41 |

Twenty findings add about 0.2 seconds, which is not felt. Writing a record reads no earlier beliefs, so findings add nothing
to it.

We considered one event with all the numbers of a run, which would hold four times as many runs. A correction would then name
an object and a place in it, and the event would have four lists that must have one length. We keep one object for each number,
and ask Prosopon for a store in one request (`docs/what-was-missing.md`).

A record of a run can be refused only at the instants of its own run, so adding one reads the store at those alone. In the
second store a number dated in the past has 36,000 later instants after it, and reading the store at each takes a quarter of
a second. Reading at all of them would take hours. Reading at those of its run takes 2 seconds.

A store holds what somebody will look at. A project with more runs than this keeps its sweeps in files, and writes the runs that
a page shows.

## How a project with many old files moves

Only what its pages show moves. This command comes after the second step, because it is the pages that say what to move:

```console
$ dialectic take FILE --store DIR --actor ACTOR
```

`FILE` is a plain table, one row for each measurement, with a tab between its columns: `run`, `group`, `command`, `launched`,
`end`, `why`, `name`, `value`, `unit`, `on`. Each project writes its own small script from its files to this table. The command
writes all of the rows or none, and checks the store once.

What an old file cannot tell is left out, and not guessed:

- *No end*: the run is written as `lost`, with "its file does not say how it ended". This is what `lost` means.
- *No command*: the command is empty, and the page says that nobody wrote it.
- *No date of launch*: the record has the date on which it was written.
- *No unit, or nothing said of what it was measured on*: the row is refused, and the command names it. A number without these is
  no measurement.
- *Predictions*: an old run tests none, because a run names predictions registered before it. Its evidence is in the store as
  `recall` or `observe`, under the group of its runs. The page of such a run leads to the evidence of its group.

## What a person sees

The page answers what we found, what we believe, why, and what to test next (`AGENTS.md`, "Four questions").

Everything has one place, and each opens as a window of the desktop that the page has:

| Address | What it is | Up from it |
|---|---|---|
| `#` | the micropapers, then the claims and tests, then the runs that are going | |
| `#micropaper.NAME` | one micropaper | `#` |
| `#run.NAME` | one result | `#` |
| `#claim.NAME` | one claim | `#` |
| `#claim.NAME/evidence.ID` | one prediction or other evidence | its claim |

**On a phone** (412 wide) one window fills the screen:

```text
 What we found                      The controller saves a seventh
 ─────────────────────────────      ─────────────────────────────
 The controller saves a seventh     Can a learned controller use
 Likely, 0.90; Likely, 0.57 ·  ›    less energy, and keep the home
 12 November                        as warm?

 The goal                           It used 0.86 of the
 ...                                thermostat's energy ...
                                    thermostat ██████████████ 1
 Runs that are going                learned    ████████████   0.86  ›
 hour-2, since 8 November       ›   It rests on
                                    The learned controller uses ... ›
```

**At 1280** the list stands at the left, and the micropaper beside it with twice the share. A press on a bar opens the run in a
third window, or over the micropaper where the screen has no room. Prosopon's desktop decides this, as it does for a claim.

The first page is called "What we found" where the store holds a micropaper, and "What we believe" where it holds none.

**The way back from a picture** takes three presses:

1. A press on a bar or a number opens the run it was measured on. The run's page says its command, how it ended, its
   measurements, and what it tested. Under a film, a row opens the run that made it.
2. A press on a prediction there opens what it said before the run, and what came out.
3. A press on the claim there opens the claim, with its belief.

**The states.** There are no others:

| Of | State | What it says |
|---|---|---|
| the first page | with micropapers | "What we found": each micropaper with the belief in its claims and its date, then the claims and tests, then the runs that are going |
| | with none | "What we believe": the claims and tests, then the runs that are going |
| a micropaper | as written | the question, then each finding and telling section in order, and who wrote it and when |
| | beliefs under findings have moved | at the top and in the list, how many of its findings that touches |
| | newer evidence than some findings | in the list, the date of the newest |
| a finding | as written | its statement, its picture, and the claims it rests on with their beliefs |
| | a belief under it has moved | beside its words, that the belief has moved since they were written, with the belief then and the belief now |
| | older than its evidence | also "Newer evidence than its words", with the date of that evidence |
| a telling section | as written | its heading, its words and its pictures |
| | a number it shows was corrected | also "Newer evidence than its words", with the date of the correction |
| a picture | drawn | the numbers, the bars or the film |
| | not here | of a film: what it shows, its size, its run and its SHA-256 |
| | not read | that it names a number or a film that this reading does not hold |
| a run | going | "It is going", its command and who launched it |
| | ended well | "It ended well", and who wrote so |
| | failed | "It failed", why, and who wrote so |
| | lost | "It was lost, and nobody saw it end", what was seen last, and who wrote so |
| | that made films | each film, under "It made" |
| a claim's open test | tested by no run | what it said, and how far it should move the belief |
| | tested by runs | also how many test it and how they stand, each going run by its name |

A finding has the beliefs of its claims, each in the IPCC's words as on every other page. Neither a finding nor a micropaper has
a number of its own, because a number for several claims needs a parent claim.

*What is reused.* Prosopon's `components` has a bar in a row (`item` with `measured`), a film (`film`), a link in a sentence,
titles, sentences and lists. `tiles` and `tileshost` have the windows and the addresses. `viewtree` draws them. The words of a section are plain
paragraphs. `typeset` can draw Typst in the page, at the cost of several megabytes, and we take it when a micropaper needs
mathematics. The catalogue has no curve over anything but time, and no picture from a file. We ask Prosopon for them
(`docs/what-was-missing.md`).

*The example* is the heat pump with a dozen runs, two going and one lost, three measurements each, and one micropaper with two
findings. A journey in a browser presses a finding's bar and reaches its claim in three presses.

## What we chose

- A lost run is its own end, and not a failed run with a reason, because the two ask for different actions.
- A bad end stands over a good one. Somebody who found the output cut off knows more than the program that exited cleanly.
- A correction needs no reason. The number it replaces stays on the page under it, with its writer and its date.
- Two numbers for one quantity are refused. Two measurements of one thing that are both meant to stand differ in what they were
  measured on, and say so.
- A finding names claims by name and measurements by object, and a micropaper names findings by object. A claim's belief is meant to move, and a measurement is not.
- No second store, no server, no language for papers or charts, and no change to what a claim, a prediction or an outcome means.
