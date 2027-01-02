# The desk

The desk is the page of this repository: one place where a person sees what a research project has found, what is asked of
them, and what runs. This note says what we decided before we wrote it. A project brings its content and no code.

It has two sides. The *tracker* is what is true now: beliefs, experiments and goals, each computed from the store. A
*micropaper* tells one story from it. A person types its words once, and the page reads its numbers and its beliefs again
each time it draws it. Each thing has one home, and every other page names it and links to it.

We build it in this order, each step one pull request:

1. Today, Beliefs and Micropapers, over the store of the worked example. **This step is built.**
2. Experiments: planned, running and read, and what comes next.
3. Goals, and questions to a person.
4. The door for a project, tried by a second example that has drawings and no runs.

## 1. What is in the record

A *fold* is a function of what a reading of the store holds. Most of the desk is one.

| On the desk | Where it comes from | What we do |
|---|---|---|
| a micropaper, its question, its findings and their pictures | `Micropaper`, `Finding`, `View` | a fold |
| the words under a finding's statement | a section that only tells, after the finding | nothing: it is there |
| what a belief was when the words were written | a reading at the finding's instant (`Tree::believed`) | a fold |
| what is new since a person looked | the difference of two readings (`news`) | a fold of the store and of the records that were seen |
| a belief, its line, and what it rests on | `Numbers`, `picture`, `context` | a fold |
| a belief after a yes and after a no | the reading with the outcome put in (`belief::after`) | a fold |
| an experiment that runs or is read | `Run` with its state, and the predictions it tests | a fold, step 2 |
| an experiment that is planned | `Proposal`, in the order of `plan` | a fold, step 2 |
| which plan a run carries out | not there: `done` closes a proposal and names no run | a record, step 2 |
| what a prediction says, in a sentence | not there: a prediction has its rival and its two probabilities, and no words of its own | a record, step 2 |
| when a run will say something, and the machine it is on | not there | the project's own: the program that watches the machines knows it |
| a drawing | not there: the schema has films alone | a record like a film, by the SHA-256 of its bytes, step 4 |
| a short name | not there | nothing: a title is cut at a word and ends with dots (`words::short`) |
| a goal with a level and a range | the store has one goal, as a term | a value that the desk is given, step 3 |
| a question to a person, and the answer | not there | two records, step 3 |

### What is new

"New" means since the person pressed "I have seen these". What they have seen is a set of records, and not a time. A store has
several writers, and a record keeps the date of its writing, so one that is written at 10:00 on one machine can arrive at
12:00, after the person looked. A press therefore keeps the heads of the store as it was read, which are the records that no
other rests on. The person has seen those and everything they rest on, and a record that arrives later is new, whatever its
date. Opening a page marks nothing.

What is new is then the difference of two readings (`news`): the store as it is, and the part of it that the person has seen
(`store::below`). It holds the micropapers that the earlier reading does not hold as they are, and the claims whose belief a
page writes as another number. The day after "Since" is the date of the last record that they had seen. A person who never
looked sees everything, with each belief against the number that it was stated with.

A press can be taken back, with "Show them as new again", because one slip while scrolling would hide what is new for good.
The device keeps one set that only grows (`dialectic_app::Looks`), of two kinds of element:

- a *press*: the presses that counted when it was made, and the heads of the store that they do not hold. So a press costs
  only what is new since the one before it, and it holds all that they hold.
- a *take-back*: the names of presses, each the SHA-256 of what the press says.

What counts is the presses that no take-back names. Two tabs join their sets by union, and the order changes nothing, also
when one took back a press that the other has not heard of. A press that was made over one that was taken back still
counts, because the person said it later. The button stands under "Nothing new", and takes back the last press alone.

On a store of 18,660 objects the first page takes 0.28 seconds after a press and 0.13 before one, once for each time the
page is opened, and the first press keeps 208 kB. A reading of a past instant (`at=`) says what of it is new and takes no
press, because it does not show all that the store holds.

### Where a belief has fallen

A belief has *fallen* when it is at least five points lower than when the words on it were written. Five points is more
than rounding moves it, and less than the weakest ratio of the coarse scale moves a belief of one half. The sign stands at
the finding that rests on the belief. The top of the micropaper and its row in a list only count it or name it. A belief that
rose has no sign: its row says what it was. Evidence that came later and moved no number has none either, and a number
that was corrected has, because a statement may hold the old one.

### Goals, for step 3

The desk takes a goal as a value, and does not ask who computed it:

```rust
/// A goal as the desk draws it. `low <= now <= high`.
pub struct Goal { pub name: String, pub says: Said, pub reach: Reach, pub parts: Vec<Part> }
/// Where it stands, and the lowest and the highest that the open experiments could leave it at.
pub struct Reach { low: f64, now: f64, high: f64 }
```

The goal of the store gives one such value: its level is the value at the beliefs of now, and its ends are the values with
every open test failed and with every one held. A plan model outside this repository can give others. What is above `high` is the rest,
which no open experiment reaches.

### Questions, for step 3

A question is a record, `Asked`: the question, its options, the one that is recommended and why, and the micropaper or the
claims behind it. Whoever writes the micropaper writes it, by a command, as every other record. An answer is a record too,
`Answered`, under the actor of the person who answers, so that the store says who decided what and when. A page that is only
served as files cannot write one. It shows the answer as a command to copy, and a project that runs a server gives the desk
a path to post it to. So an answer never lives on one device alone.

## 2. The door for a project

A project that has only a store has a good desk, with no code. This is all that it writes, as it would stand in the README:

```console
$ ls my-project
store/      every record, written by `dialectic`
things/     its films, each named by its SHA-256
$ nix run "github:fulfilium/dialectic?dir=page#carry" -- my-project/store site
```

`site` is the desk, as a few files for any host. That works today. Step 4 adds what a project may have beside it, each a
file that may be absent: `things/` also holds its drawings, and `look.css` gives the tokens of its look.

A project that has a program of its own puts the desk on its desktop beside its pages, and writes the values that no record
holds. `page/tests/neighbour` does the first today, in one enum and one `impl`. In step 4 it also gives its goals and the
hours of its runs:

```rust
let desk = Claims::open(kept).with(Given { goals, speaks, answers: "/answers" });
```

What the desk is given has one type, and each list in it may be empty. A list that is empty draws nothing: no heading, and
no name in the bar.

## 3. What becomes of the old pages

Each was replaced in the step that builds its successor, and no old address is kept.

| It was | It is |
|---|---|
| the first page, a list of everything | Today, Micropapers and Beliefs |
| `#claim.NAME` | `#beliefs/NAME` |
| `#claim.NAME/evidence.ID` | `#beliefs/NAME/ID` |
| `#micropaper.NAME` | `#micropapers/NAME` |
| `#run.NAME` | `#runs/NAME`, until the experiments of step 2 |
| the tests to run next, on the first page | on the belief that each would change; what comes next returns with step 2 |
