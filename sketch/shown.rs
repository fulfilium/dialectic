//! What each page draws. A row leads to a thing, and a mention in words (↗) to one of another application.

use std::collections::BTreeSet;
use std::num::NonZeroU8;
use std::time::Duration;

use components::{
    Back, Body, Chosen, Field, Fold, Go, Heard, Item, Keyed, Label, Layout, Leads, Places, Sentence, Shape, Share,
    Sign, Steps, Telling, Title, Typed, Unkeyed, Write, button, choice_of_lines, column, field, film, item, link,
    mention, rows, section, sentence, steps,
};
use prosopon::Never;
use viewtree::asks::Handle;
use viewtree::gap::Mark;
use viewtree::host::Hosted;
use viewtree::{Moment, Node, Program, Subs};

use crate::desk::{Asked, Project, Told, open};
use crate::draw;
use crate::page::Page;
use crate::sheet::{
    At, Belief, Experiment, Finding, Goal, GoalReach, Micropaper, Pair, Picture, Question, Reach, Rests, Sheet, Speaks,
    State, Test, Tried,
};

/// How many rows a list shows before it folds.
const FEW: usize = 7;
/// How many of the beliefs of a finding a page shows before it folds.
const MOVED: usize = 3;
/// How many lines the field for his own words grows to.
const LINES: NonZeroU8 = NonZeroU8::new(4).expect("four is not zero");

/// The program of every page.
pub struct Shown;

#[derive(Debug, Clone)]
pub struct Model {
    told: Told,
    /// The lists he unfolded, by their headings.
    unfolded: BTreeSet<String>,
    /// What he typed in the field of the page: a search, or an answer in his own words.
    typed: String,
}

#[derive(Debug, Clone)]
pub enum Msg {
    Told(Box<Told>),
    Folded(String),
    Typed(String),
    /// Something for the desk. What he sent from the field leaves it.
    Ask(Asked),
    /// Nothing follows: a key in the search field that types nothing, or the desk's answer, whose news comes as `Told`.
    Nothing,
}

/// The one ask that is answered.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub enum Sent {
    Sent,
}
viewtree::kinded!(Sent: Sent);

type Effect = prosopon::Effect<Sent, Asked, Never>;
type Slot = prosopon::Slot<Never, Sent, Never>;

impl Program for Shown {
    type Model = Model;
    type Msg = Msg;
    type Effect = Effect;
    type Flags = Told;
    type Slot = Slot;
    type Sub = prosopon::Sub<Never>;

    fn init(told: Told) -> (Model, Vec<Effect>) {
        (Model { told, unfolded: BTreeSet::new(), typed: String::new() }, Vec::new())
    }

    fn update(model: &mut Model, msg: Msg) -> Vec<Effect> {
        match msg {
            Msg::Told(told) => model.told = *told,
            Msg::Folded(list) => {
                if !model.unfolded.remove(&list) {
                    model.unfolded.insert(list);
                }
            }
            Msg::Typed(typed) => model.typed = typed,
            Msg::Ask(body) => {
                if matches!(&body, Asked::Answer { words, .. } if *words == model.typed.trim()) {
                    model.typed.clear();
                }
                return vec![prosopon::Effect::Post { ask: Sent::Sent, path: "/desk".into(), body }];
            }
            Msg::Nothing => {}
        }
        Vec::new()
    }

    fn subscriptions(_: &Model) -> Subs<Slot, Self::Sub> {
        Subs::new()
    }

    fn view(model: &Model) -> Node<Msg> {
        let sheet = model.told.project.sheet();
        let view = View { sheet, model };
        let drawn = match &model.told.page {
            Page::Today => Some(view.today()),
            Page::Micropapers => Some(view.micropapers()),
            Page::Beliefs => Some(view.beliefs()),
            Page::Goals => Some(view.goals()),
            Page::Question(name) => sheet.question(name).map(|q| view.question(q)),
            Page::Micropaper(name) => sheet.micropaper(name).map(|f| view.micropaper(f)),
            Page::Belief(name) => sheet.belief(name).map(|b| view.belief(b)),
            Page::Goal(name) => sheet.goal(name).map(|g| view.goal(g)),
            Page::Experiment { goal, name } => sheet.experiment_under(goal, name).map(|x| view.experiment(x)),
        };
        drawn.unwrap_or_else(|| components::page("Not there", Back::Nowhere, read("The desk does not hold this.")))
    }
}

impl Hosted for Shown {
    type Told = prosopon::Effect<Handle, Asked, Never>;
    fn told(effect: Effect, ask: impl FnMut(Slot) -> Handle) -> Self::Told {
        prosopon::told(effect, ask)
    }

    type Input = prosopon::Input<Told, Handle, Handle, Handle, viewtree::Beside>;
    fn input(input: Self::Input, slot: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        match input.resolve(slot)? {
            prosopon::Input::Context(told) => Some(Msg::Told(Box::new(told))),
            prosopon::Input::Answered { ask: Sent::Sent, .. } => Some(Msg::Nothing),
            // A window's program keeps nothing on the device and no place in the address: the desktop does.
            prosopon::Input::Moved { .. } | prosopon::Input::Kept { ask: Sent::Sent, .. } => None,
            prosopon::Input::Held { ask, .. }
            | prosopon::Input::Changed { ask, .. }
            | prosopon::Input::Heard { ask, .. }
            | prosopon::Input::Opened { ask }
            | prosopon::Input::Lost { ask } => match ask {},
        }
    }

    type Reply = prosopon::Reply<Handle, Handle>;
    fn reply(reply: Self::Reply, _: Vec<u8>, slot: impl FnOnce(Handle) -> Option<Slot>) -> Option<Msg> {
        reply.resolve(slot).map(|_| Msg::Nothing)
    }
}

/// What a page is drawn from.
struct View<'a> {
    sheet: &'static Sheet,
    model: &'a Model,
}

type Row = (String, Node<Msg>);

fn read(words: impl Into<Sentence>) -> Node<Msg> {
    sentence(Telling::Read, words)
}

fn note(words: impl Into<Sentence>) -> Node<Msg> {
    sentence(Telling::Note, words)
}

fn percent(share: f64) -> String {
    format!("{:.0}%", 100.0 * share)
}

/// `now` on a scale, with a circle where it was.
fn since(was: f64, now: f64) -> Places {
    Places::from(Share::clamped(now)).with(Sign::Before, Share::clamped(was))
}

/// Parts one under another, each known by its place.
fn under(parts: impl IntoIterator<Item = Node<Msg>>) -> Node<Msg> {
    column(parts.into_iter().enumerate().map(|(n, part)| (n.to_string(), part)))
}

fn piled(parts: impl IntoIterator<Item = Node<Msg>>) -> Node<Msg> {
    rows(parts.into_iter().enumerate().map(|(n, part)| (n.to_string(), part))).into()
}

/// A section, and nothing where it has no rows.
fn some(heading: &str, rows: Vec<Node<Msg>>) -> Option<Node<Msg>> {
    (!rows.is_empty()).then(|| section(heading, piled(rows)))
}

fn to(page: &Page) -> Go<Msg> {
    Go::Link(page.href())
}

fn away(words: &str, page: &Page, behind: impl Into<String>) -> Node<Msg> {
    mention(words, Leads::To(page.href()), behind)
}

impl View<'_> {
    /// A page of parts, which says first where its project is made up.
    fn page(&self, title: impl Into<Title>, parts: Layout<Msg>) -> Node<Msg> {
        let invented = match self.model.told.project {
            Project::Real => None,
            Project::Invented => Some(trial(
                "This project is made up, papers and all, to show a desk with drawings and no films. ",
                "Back to the real one",
                "?",
            )),
        };
        components::page(title, Back::Nowhere, column(Layout::empty().with("invented", invented).then(parts)))
    }

    fn looked(&self) -> At {
        self.model.told.written.looked(self.sheet)
    }

    /// A row that leads to `page`, marked where that is open.
    fn leads(&self, row: Item<Msg>, page: &Page) -> Node<Msg> {
        let row = if open(&self.model.told, page) { row.current(to(page)) } else { row.opens(to(page)) };
        row.draw(Mark::Quiet)
    }

    /// The first `few` rows under `heading`, and a line for the rest.
    fn list(&self, heading: &str, few: usize, all: Vec<Row>) -> Option<Node<Msg>> {
        let fold = Fold::of_open(self.model.unfolded.contains(heading));
        (!all.is_empty()).then(|| section(heading, rows(all).first(few, fold, Msg::Folded(heading.to_owned()))))
    }

    fn today(&self) -> Node<Msg> {
        let (sheet, looked) = (self.sheet, self.looked());
        let new: Vec<&Micropaper> = sheet.micropapers.iter().filter(|f| f.at > looked).collect();
        let since = |words: &str| [Sentence::from(words), Sentence::from(Moment(looked))];
        let answers = &self.model.told.written.answers;
        let (answered, waiting): (Vec<&Question>, Vec<&Question>) =
            sheet.questions.iter().partition(|q| answers.contains_key(&q.name));
        let asks = |questions: Vec<&Question>| questions.into_iter().map(|q| self.asked(q)).collect();

        let (title, lead, more) = match new.split_first() {
            Some((first, rest)) => {
                let rows = rest.iter().map(|f| self.micropaper_row(f)).collect();
                let seen = button("I have seen these", Go::Act(Msg::Ask(Asked::Seen)));
                let more = Layout::empty()
                    .with("more", self.list("Also new", FEW, rows))
                    .with("moved", some("What moved", self.most_moved()))
                    .with("seen", seen);
                (Title::new("New to you").facts([joined(since("Since "))]), Some(self.card(first)), more)
            }
            None => {
                let latest = sheet.micropapers.iter().take(MOVED).map(|f| self.micropaper_row(f)).collect();
                let back = || button("Show them as new again", Go::Act(Msg::Ask(Asked::NotSeen)));
                let more = Layout::empty()
                    .with("latest", self.list("The latest", FEW, latest))
                    .with("back", (looked == sheet.built).then(back));
                (Title::new("Nothing new").facts([joined(since("You have seen all up to "))]), None, more)
            }
        };
        let going = sheet.experiments.iter().filter(|x| x.going());
        let next = sheet.experiments.iter().find(|x| !x.going());
        let trial = match self.model.told.project {
            Project::Real => Some(trial(
                "This page is a trial, and the real desk is as it was. What you say stays on this device. ",
                "A made-up project, with drawings and no films",
                "?invented",
            )),
            Project::Invented => None,
        };
        let body = Layout::empty()
            .with("lead", lead)
            .with("asked", some("We ask you", asks(waiting)))
            .then(more)
            .with("running", some("Running now", going.map(|x| self.leads(row_of(x), &x.page())).collect()))
            .with("next", next.map(|x| section("Next", self.next(x))))
            .with("answered", some("You answered", asks(answered)))
            .with("built", note([Sentence::from("As of "), Sentence::from(Moment(sheet.built))]))
            .with("trial", trial);
        self.page(title, body)
    }

    /// A micropaper in its middle size: its first picture and its headline.
    fn card(&self, micropaper: &Micropaper) -> Node<Msg> {
        let at = Page::Micropaper(micropaper.name.clone());
        let title = Title::new(micropaper.title.as_str()).when(Moment(micropaper.at));
        let card = Layout::empty()
            .with("picture", micropaper.findings.first().and_then(pictured))
            .with("title", self.leads(item(title), &at));
        rows(card).into()
    }

    /// A micropaper in its small size.
    fn micropaper_row(&self, micropaper: &Micropaper) -> Row {
        let fell = micropaper.rests().find_map(|r| self.fell(r));
        let fell =
            fell.map(|(then, now)| format!("A belief under it fell since, from {} to {}", percent(then), percent(now)));
        let title = Title::new(micropaper.title.as_str()).when(Moment(micropaper.at)).facts(fell);
        (micropaper.name.clone(), self.leads(item(title), &Page::Micropaper(micropaper.name.clone())))
    }

    /// The beliefs that moved most since he looked, and the goal that did.
    fn most_moved(&self) -> Vec<Node<Msg>> {
        let looked = self.looked();
        let beliefs = self.sheet.beliefs.iter().filter(|b| b.moved_after(looked)).take(MOVED);
        let beliefs = beliefs.map(|b| self.number(b, b.at(looked), b.now));
        let goals = self.sheet.goals.iter().filter_map(|goal| {
            let new = self.sheet.micropapers.iter().take_while(|f| f.at > looked);
            let first = new.flat_map(|f| &f.goals).filter(|g| g.goal == goal.name).last()?;
            Some((goal, first.was, goal.reach.now))
        });
        let goal = goals.max_by(|a, b| (a.2 - a.1).abs().total_cmp(&(b.2 - b.1).abs()));
        beliefs.chain(goal.map(|(goal, was, now)| self.level(goal, was, now))).collect()
    }

    /// A belief with its number, and what that was.
    fn number(&self, belief: &Belief, was: f64, now: f64) -> Node<Msg> {
        let title = Title::new(belief.short.as_str()).facts([format!("It was {}", percent(was))]);
        self.leads(item(title).measured(percent(now), since(was, now)), &Page::Belief(belief.name.clone()))
    }

    /// A belief under a finding, as it is now, with what it was when the words were written, or before they moved it.
    fn rests(&self, rests: &Rests) -> Option<Row> {
        let belief = self.sheet.belief(&rests.belief)?;
        let then = (percent(rests.then) != percent(belief.now)).then_some((rests.then, "when this was written"));
        let was = then.or(rests.before.map(|before| (before, "before this")));
        let facts = was.map(|(was, when)| format!("It was {} {when}", percent(was)));
        let row = item(Title::new(belief.short.as_str()).facts(facts))
            .measured(percent(belief.now), since(was.map_or(belief.now, |(was, _)| was), belief.now));
        Some((belief.name.clone(), self.leads(row, &Page::Belief(belief.name.clone()))))
    }

    /// What a belief was when the words on it were written and what it is now, where it fell.
    fn fell(&self, rests: &Rests) -> Option<(f64, f64)> {
        let now = self.sheet.belief(&rests.belief)?.now;
        rests.fell(now).then_some((rests.then, now))
    }

    /// A goal with its level, and what that was.
    fn level(&self, goal: &Goal, was: f64, now: f64) -> Node<Msg> {
        let title = Title::new(format!("Goal: {}", goal.short)).facts([format!("It was {}", percent(was))]);
        self.leads(item(title).measured(percent(now), since(was, now)), &Page::Goal(goal.name.clone()))
    }

    fn asked(&self, question: &Question) -> Node<Msg> {
        let says = match self.model.told.written.answers.get(&question.name) {
            Some(words) => format!("You said: {words}"),
            None => format!("We recommend: {}", question.recommend),
        };
        let row = item(Title::new(question.question.as_str()).facts([says]));
        self.leads(row, &Page::Question(question.name.clone()))
    }

    /// The experiment that comes next, and what it could do to the goal it stands under.
    fn next(&self, next: &Experiment) -> Node<Msg> {
        let row = self.leads(row_of(next), &next.page());
        let does = next.reach.first().and_then(|r| self.could(r));
        let why = note("It comes first because it may add the most to the goals for each hour of work.");
        piled(std::iter::once(row).chain(does).chain([why]))
    }

    fn could(&self, GoalReach { goal, reach }: &GoalReach) -> Option<Node<Msg>> {
        let named = &self.sheet.goal(goal)?.short;
        let (now, high) = (percent(reach.now), percent(reach.high));
        let words = if reach.now - reach.low >= 0.005 {
            format!("{named}: now {now}, then between {} and {high}", percent(reach.low))
        } else {
            format!("{named}: now {now}. A yes makes it {high}, and a no closes this way")
        };
        Some(column([("picture", draw::reach(*reach)), ("words", note(words))]))
    }

    fn micropapers(&self) -> Node<Msg> {
        let sought = self.model.typed.trim().to_lowercase();
        let holds = |f: &&Micropaper| {
            let told = f.findings.iter().flat_map(|told| [&told.title, &told.words]);
            [&f.title, &f.short, &f.asks].into_iter().chain(told).any(|words| words.to_lowercase().contains(&sought))
        };
        let (new, old): (Vec<&Micropaper>, Vec<&Micropaper>) =
            self.sheet.micropapers.iter().filter(holds).partition(|f| f.at > self.looked());
        let all = |found: Vec<&Micropaper>| -> Vec<Row> { found.into_iter().map(|f| self.micropaper_row(f)).collect() };
        let none = (new.is_empty() && old.is_empty()).then(|| read("No micropaper has these words."));
        let search = Field::new("search", "Find a micropaper", Keyed::Search { most: None }, self.model.typed.as_str());
        let search = field(&search, |heard| match heard {
            Heard::Typed(Typed(words)) => Msg::Typed(words),
            Heard::Escape => Msg::Typed(String::new()),
            Heard::Enter => Msg::Nothing,
        });
        let body = Layout::empty()
            .with("search", search)
            .with("none", none)
            .with("new", self.list("New to you", FEW, all(new)))
            .with("old", self.list("Seen", FEW, all(old)));
        self.page("Micropapers", body)
    }

    /// A micropaper at full size: the question it began with, and its findings in the order of its story.
    fn micropaper(&self, micropaper: &Micropaper) -> Node<Msg> {
        let all = &micropaper.findings;
        let fallen = all.iter().filter(|f| f.rests.iter().any(|r| self.fell(r).is_some())).count();
        let fallen = (fallen > 0).then(|| {
            let which = if let [_] = all.as_slice() {
                "it".to_owned()
            } else {
                format!("{fallen} of its {} findings", all.len())
            };
            note(format!("Since this was written, a belief under {which} has fallen."))
        });
        let findings = all.iter().enumerate().map(|(n, finding)| {
            // A lone finding is what the headline says.
            let title = (all.len() > 1).then(|| item(finding.title.as_str()).draw(Mark::Quiet));
            (format!("finding {n}"), self.finding(&micropaper.name, title, finding))
        });
        let unknown = self.sheet.experiments.iter().filter(|x| {
            let tests = |b: &&Belief| b.tests.iter().any(|t| t.experiment == x.name) || x.beliefs.contains(&b.name);
            self.sheet.beliefs.iter().filter(tests).any(|b| micropaper.about(&b.name))
        });
        let unknown = unknown.map(|x| (x.name.clone(), away(&x.short, &x.page(), said(x))));
        let goals = micropaper.goals.iter().filter_map(|g| Some(self.level(self.sheet.goal(&g.goal)?, g.was, g.now)));
        let raised = self.sheet.questions.iter().filter(|q| q.micropaper == micropaper.name);
        let raised = raised.map(|q| away(&q.question, &Page::Question(q.name.clone()), "We ask you")).collect();
        let body = Layout::empty()
            .with("fallen", fallen)
            .with("asks", read(micropaper.asks.as_str()))
            .then(findings.fold(Layout::empty(), |all, (key, finding)| all.with(key, finding)))
            .with("goals", some("What it moved", goals.collect()))
            .with("unknown", self.list("What we do not know yet", MOVED, unknown.collect()))
            .with("raised", some("It asks you", raised))
            .with("whole", micropaper.page.as_deref().map(|at| read(link("Read the whole micropaper", at))));
        self.page(Title::new(micropaper.title.as_str()).when(Moment(micropaper.at)), body)
    }

    /// A finding of the micropaper `of`: what it says, the picture that shows it, and the beliefs it rests on.
    fn finding(&self, of: &str, title: Option<Node<Msg>>, finding: &Finding) -> Node<Msg> {
        let fell = finding.rests.iter().any(|r| self.fell(r).is_some());
        let too_much =
            fell.then(|| note("We are less sure of this than when it was written, so its words may say too much."));
        let list = format!("{of} {}", finding.title);
        let fold = Fold::of_open(self.model.unfolded.contains(&list));
        let rests: Vec<Row> = finding.rests.iter().filter_map(|r| self.rests(r)).collect();
        let rests = (!rests.is_empty()).then(|| Node::from(rows(rests).first(MOVED, fold, Msg::Folded(list))));
        let parts = Layout::empty()
            .with("title", title)
            .with("words", read(finding.words.as_str()))
            .with("picture", pictured(finding))
            .with("rests", rests)
            .with("too much", too_much);
        column(parts)
    }

    fn beliefs(&self) -> Node<Msg> {
        let (moved, still): (Vec<&Belief>, Vec<&Belief>) =
            self.sheet.beliefs.iter().partition(|b| b.moved_after(self.looked()));
        let row = |b: &Belief| {
            let row = item(b.short.as_str()).measured(percent(b.now), since(b.at(self.looked()), b.now));
            (b.name.clone(), self.leads(row, &Page::Belief(b.name.clone())))
        };
        let body = Layout::empty()
            .with("moved", self.list("Moved since you looked", FEW, moved.into_iter().map(row).collect()))
            .with("still", self.list("The others", FEW, still.into_iter().map(row).collect()));
        self.page("Beliefs", body)
    }

    /// A belief: how sure we are, what would change that, and what did.
    fn belief(&self, belief: &Belief) -> Node<Msg> {
        let tests = belief.tests.iter().map(|t| self.test(t, belief.now));
        let planned = self.sheet.experiments.iter().filter(|x| x.beliefs.contains(&belief.name));
        let planned = planned.map(|x| away(&x.short, &x.page(), said(x)));
        let open = some("What would change it", tests.chain(planned).collect());
        let nothing = (open.is_none() && !self.sheet.experiments.is_empty())
            .then(|| section("What would change it", read("Nothing that we run or plan tests it.")));
        let did = belief.evidence.iter().enumerate().map(|(n, e)| {
            let moved = format!("from {} to {}", percent(e.was), percent(e.now));
            let row = match e.micropaper.as_deref().and_then(|name| self.sheet.micropaper(name)) {
                Some(f) => {
                    let title = Title::new(f.short.as_str()).when(Moment(e.at));
                    let facts = [format!("{}: {}, {moved}", e.outcome, e.said)];
                    self.leads(item(title.facts(facts)), &Page::Micropaper(f.name.clone()))
                }
                None => {
                    let title = Title::new(capital(&e.said)).when(Moment(e.at));
                    item(title.facts([format!("{}, {moved}", e.outcome)])).draw(Mark::Quiet)
                }
            };
            (n.to_string(), row)
        });
        let goal = belief.goal.as_deref().and_then(|g| self.sheet.goal(g));
        let goal = goal.map(|g| {
            away(&g.short, &Page::Goal(g.name.clone()), format!("A goal that reads it, at {}", percent(g.reach.now)))
        });
        let body = Layout::empty()
            .with("sure", read(format!("{} that it is so: {}.", capital(&belief.word), percent(belief.now))))
            .with("course", course(belief, self.sheet.built))
            .with("says", read(format!("{}.", belief.says.trim_end_matches('.'))))
            .with("open", open)
            .with("nothing", nothing)
            .with("did", self.list("What moved it", FEW, did.collect()))
            .with("why", section("Where it began", read(belief.why.as_str())))
            .with("rival", belief.rival.as_deref().map(|r| section("What else would explain it", read(capital(r)))))
            .with("goal", goal.map(|g| section("What hangs on it", g)));
        self.page(belief.short.as_str(), body)
    }

    /// An open test of a belief that stands at `now`.
    fn test(&self, test: &Test, now: f64) -> Node<Msg> {
        let words = capital(&test.on.replace('-', " "));
        let behind = format!("It holds with {}", test.line);
        let row = match self.sheet.experiment(&test.experiment) {
            Some(x) => away(&words, &x.page(), behind),
            None => read(behind),
        };
        column([("test", row), ("either", draw::either(now, test.failed, test.held))])
    }

    fn goals(&self) -> Node<Msg> {
        let all = self.sheet.goals.iter().map(|g| {
            let Reach { now, high, .. } = g.reach;
            let could = if percent(high) == percent(now) {
                "Nothing that is open would raise it".to_owned()
            } else {
                format!("What is open could make it {}", percent(high))
            };
            let places = Places::from(Share::clamped(now)).with(Sign::Against, Share::clamped(high));
            let row = item(Title::new(g.short.as_str()).facts([could])).measured(percent(now), places);
            self.leads(row, &Page::Goal(g.name.clone()))
        });
        self.page("Goals", Layout::empty().with("all", piled(all)))
    }

    /// A goal: where it stands, what each open experiment could make of it, and what no experiment reaches.
    fn goal(&self, goal: &Goal) -> Node<Msg> {
        let could = self.sheet.experiments.iter().filter_map(|x| {
            let here = x.reach.iter().find(|r| r.goal == goal.name).map(|r| r.reach);
            (here.is_some() || x.goal == goal.name).then(|| {
                let row = match (x.goal == goal.name, here) {
                    (true, Some(Reach { low, now, high })) => {
                        let places = [low, high].map(Share::clamped);
                        let places = places
                            .into_iter()
                            .fold(Places::from(Share::clamped(now)), |all, end| all.with(Sign::Against, end));
                        let row = row_of(x).measured(format!("{} to {}", percent(low), percent(high)), places);
                        self.leads(row, &x.page())
                    }
                    (true, None) => self.leads(row_of(x), &x.page()),
                    (false, here) => {
                        let could = here.map(|Reach { low, high, .. }| match (percent(low), percent(high)) {
                            (low, high) if low == high => ". It would hardly move this".to_owned(),
                            (low, high) => format!(". It could leave this between {low} and {high}"),
                        });
                        away(&x.short, &x.page(), said(x) + could.as_deref().unwrap_or_default())
                    }
                };
                (x.name.clone(), row)
            })
        });
        let untried = goal.parts.iter().filter(|p| p.tried == Tried::Nothing);
        let untried: Vec<Node<Msg>> = untried
            .map(|p| away(&p.short, &Page::Belief(p.belief.clone()), format!("It stands at {}", percent(p.now))))
            .collect();
        let rest = format!(
            "Were all of them to go well, it would stand at {}. We have no idea yet for the rest.",
            percent(goal.reach.high)
        );
        let rest = (!self.sheet.experiments.is_empty()).then(|| read(rest));
        let nothing = Layout::empty().with("rest", rest).with("untried", (!untried.is_empty()).then(|| piled(untried)));
        let parts = goal.parts.iter().map(|p| {
            let row = item(p.short.as_str()).measured(percent(p.now), Places::from(Share::clamped(p.now)));
            self.leads(row, &Page::Belief(p.belief.clone()))
        });
        let found = self.sheet.micropapers.iter().filter(|f| f.goals.iter().any(|g| g.goal == goal.name));
        let found = found.map(|f| {
            let moved = f.goals.iter().find(|g| g.goal == goal.name);
            let moved =
                moved.map_or(String::new(), |m| format!("It moved this from {} to {}", percent(m.was), percent(m.now)));
            (f.name.clone(), away(&f.title, &Page::Micropaper(f.name.clone()), moved))
        });
        let body = Layout::empty()
            .with("says", read(format!("{}.", goal.says)))
            .with("reach", draw::reach_said(goal.reach))
            .with("could", self.list("What is open", FEW, could.collect()))
            .with("nothing", section("What no experiment reaches", column(nothing)))
            .with("parts", some("What it rests on, the weakest first", parts.collect()))
            .with("found", self.list("What moved it", MOVED, found.collect()));
        self.page(goal.short.as_str(), body)
    }

    fn experiment(&self, x: &Experiment) -> Node<Msg> {
        let speaks = match &x.state {
            State::Running { speaks, .. } => speaks.iter().map(spoken).collect(),
            State::Read | State::Planned { .. } => Vec::new(),
        };
        let tests = self.sheet.beliefs.iter().filter_map(|b| {
            let mut here = b.tests.iter().filter(|t| t.experiment == x.name).peekable();
            here.peek()?;
            let tests = here.map(|t| {
                let line = format!("{}: it holds with {}", capital(&t.on.replace('-', " ")), t.line);
                column([("line", note(line)), ("either", draw::either(b.now, t.failed, t.held))])
            });
            let row = away(&b.short, &Page::Belief(b.name.clone()), format!("Now {}", percent(b.now)));
            Some(under(std::iter::once(row).chain(tests)))
        });
        let body = Layout::empty()
            .with("state", read(said(x)))
            .with("says", read(x.says.as_str()))
            .with("speaks", some("When it says something", speaks))
            .with("tests", some("What a yes and a no would change", tests.collect()))
            .with(
                "reach",
                some("What it could do to the goals", x.reach.iter().filter_map(|r| self.could(r)).collect()),
            );
        self.page(x.short.as_str(), body)
    }

    fn question(&self, question: &Question) -> Node<Msg> {
        let said = self.model.told.written.answers.get(&question.name);
        let own = said.filter(|words| !question.options.contains(words));
        let options = question.options.iter().chain(own).map(|option| {
            let mark = if *option == question.recommend { " (recommended)" } else { "" };
            (option.clone(), Label::from(format!("{option}{mark}")))
        });
        let name = question.name.clone();
        let say = move |words: &str| Msg::Ask(Asked::Answer { question: name.clone(), words: words.to_owned() });
        let choose = say.clone();
        let chosen = Chosen::Optional(said.cloned());
        let back = said.map(|_| {
            button("Take my answer back", Go::Act(Msg::Ask(Asked::TakeBack { question: question.name.clone() })))
        });
        let micropaper = self.sheet.micropaper(&question.micropaper);
        let micropaper = micropaper.map(|f| away(&f.title, &Page::Micropaper(f.name.clone()), "The result behind it"));
        let body = Layout::empty()
            .with("because", read(format!("We recommend the marked answer. {}.", question.because)))
            .with(
                "options",
                choice_of_lines("Your answer", &chosen, options, move |words: &String| Go::Act(choose(words))),
            )
            .with(
                "kept",
                said.map(|_| sentence(Telling::Status, "We have your answer. You can change it until we act on it.")),
            )
            .with("back", back)
            .with(
                "why",
                section("Why we ask", under(std::iter::once(read(question.behind.as_str())).chain(micropaper))),
            );
        let words = self.model.typed.trim();
        let send = if words.is_empty() { Err("Write your answer first".to_owned()) } else { Ok(Go::Act(say(words))) };
        let own = Field::new(
            "own-words",
            "Answer in my own words",
            Unkeyed::Lines { most: LINES },
            self.model.typed.as_str(),
        );
        let write = Write::new(&own, |Typed(words)| Msg::Typed(words), "Send", send);
        components::page(question.question.as_str(), Back::Nowhere, Body::Writing(column(body), write))
    }
}

fn joined(run: [Sentence; 2]) -> Sentence {
    run.into_iter().collect()
}

fn capital(words: &str) -> String {
    let mut letters = words.chars();
    letters.next().map_or(String::new(), |first| first.to_uppercase().chain(letters).collect())
}

fn pictured(finding: &Finding) -> Option<Node<Msg>> {
    match &finding.picture {
        Picture::Film { file, wide, high } => {
            Shape::of(*wide, *high).map(|shape| film(file, finding.title.as_str(), shape))
        }
        Picture::Drawing { svg, shows } => Some(draw::picture(svg.clone(), shows.as_str())),
        Picture::Numbers { bars, unit } => Some(numbers(bars, unit)),
        Picture::Nothing => None,
    }
}

/// Each number before and now, on one scale from nothing.
fn numbers(bars: &[Pair], unit: &str) -> Node<Msg> {
    let most = bars.iter().map(|p| p.was.max(p.now)).fold(f64::MIN_POSITIVE, f64::max);
    piled(bars.iter().map(|p| {
        let numbers = format!("{} \u{2192} {}{unit}", p.was, p.now);
        item(p.label.as_str()).measured(numbers, since(p.was / most, p.now / most)).draw(Mark::Quiet)
    }))
}

/// What a person must know of the trial itself, with a link to its other project.
fn trial(says: &str, other: &str, href: &str) -> Node<Msg> {
    note([Sentence::from(says), link(other, href)].into_iter().collect::<Sentence>())
}

fn row_of(x: &Experiment) -> Item<Msg> {
    let title = Title::new(x.short.as_str());
    item(match &x.state {
        State::Running { speaks, .. } => match (speaks.first(), speaks.last()) {
            (Some(first), Some(last)) => title.facts([[
                Sentence::from("The first answer about "),
                Moment(first.at).into(),
                ", the last about ".into(),
                Moment(last.at).into(),
            ]
            .into_iter()
            .collect::<Sentence>()]),
            (None, _) | (_, None) => title,
        },
        State::Read | State::Planned { .. } => title.facts([Sentence::from(said(x))]),
    })
}

/// How an experiment stands, in words.
fn said(x: &Experiment) -> String {
    match &x.state {
        State::Running { on, .. } => format!("It is training on {on}"),
        State::Read => "Its runs are done, and we are reading them".into(),
        State::Planned { hours } => format!("Not begun. It takes about {hours} hours"),
    }
}

fn spoken(speaks: &Speaks) -> Node<Msg> {
    item(Title::new(capital(&speaks.what)).when(Moment(speaks.at))).draw(Mark::Quiet)
}

/// How a belief went from where it was stated to now.
fn course(belief: &Belief, built: At) -> Option<Node<Msg>> {
    let (first, last) = (belief.course.first()?, belief.course.last()?);
    let ends = belief.course.iter().skip(1).map(|s| s.at).chain([built]);
    let levels = belief
        .course
        .iter()
        .zip(ends)
        .map(|(s, end)| Steps::level(Share::clamped(s.to), Duration::from_millis(s.at.abs_diff(end.max(s.at)))));
    let line = levels.reduce(Steps::then)?;
    let bands = [("unlikely", 0.0), ("as likely as not", 0.33), ("likely", 0.66), ("very likely", 0.9)];
    let bands = bands.map(|(word, from)| (word, Share::clamped(from)));
    let said = format!("It went from {} to {}.", percent(first.to), percent(last.to));
    Some(steps(&line, bands, [(percent(first.to), "stated"), (percent(last.to), "now")], said))
}
