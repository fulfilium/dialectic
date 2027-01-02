//! What a project says: the one file that the desk is a function of. A list that is empty draws nothing.

use std::sync::LazyLock;

use serde::Deserialize;

use crate::page::Page;

/// An instant, in milliseconds since 1970.
pub type At = i64;

#[derive(Debug, Deserialize)]
pub struct Sheet {
    pub built: At,
    /// When he looked last before he first pressed "I have seen these". The real desk reads it from its store.
    pub looked: At,
    /// The newest first.
    pub micropapers: Vec<Micropaper>,
    pub questions: Vec<Question>,
    /// Those that moved most since `looked` first.
    pub beliefs: Vec<Belief>,
    /// The one that stands lowest first.
    pub goals: Vec<Goal>,
    /// What runs, then what is planned, the most useful first.
    pub experiments: Vec<Experiment>,
}

#[derive(Debug, Deserialize)]
pub struct Micropaper {
    pub name: String,
    pub short: String,
    pub title: String,
    pub asks: String,
    pub at: At,
    /// What it tells, in the order of its story. The picture of the first stands beside the headline.
    pub findings: Vec<Finding>,
    /// The beliefs that it asks about and has no finding on yet.
    pub open: Vec<String>,
    pub goals: Vec<MovedGoal>,
    /// Where the whole paper is, if this desk does not hold it.
    pub page: Option<String>,
}

/// One thing that we learned: a statement, the picture that shows it, and the beliefs it rests on.
#[derive(Debug, Deserialize)]
pub struct Finding {
    pub title: String,
    pub words: String,
    pub picture: Picture,
    /// Those that it moved most first.
    pub rests: Vec<Rests>,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum Picture {
    Film {
        file: String,
        wide: u16,
        high: u16,
    },
    Drawing {
        svg: String,
        shows: String,
    },
    /// A number before and after for each of a few things.
    Numbers {
        bars: Vec<Pair>,
        unit: String,
    },
    Nothing,
}

/// A belief that a finding stands on.
#[derive(Debug, Deserialize)]
pub struct Rests {
    pub belief: String,
    /// What it was before the micropaper's own evidence; absent where that did not move it.
    pub before: Option<f64>,
    /// What it was when the micropaper was written.
    pub then: f64,
}

#[derive(Debug, Deserialize)]
pub struct MovedGoal {
    pub goal: String,
    pub was: f64,
    pub now: f64,
}

#[derive(Debug, Deserialize)]
pub struct Pair {
    pub label: String,
    pub was: f64,
    pub now: f64,
}

#[derive(Debug, Deserialize)]
pub struct Question {
    pub name: String,
    /// The micropaper that raised it.
    pub micropaper: String,
    pub question: String,
    pub behind: String,
    pub options: Vec<String>,
    pub recommend: String,
    pub because: String,
}

#[derive(Debug, Deserialize)]
pub struct Belief {
    pub name: String,
    pub short: String,
    pub says: String,
    pub now: f64,
    pub word: String,
    pub why: String,
    pub rival: Option<String>,
    /// The number after each thing that moved it, the first as it was stated.
    pub course: Vec<Step>,
    /// The newest first.
    pub evidence: Vec<Evidence>,
    pub tests: Vec<Test>,
    /// The goal that reads it.
    pub goal: Option<String>,
}

impl Micropaper {
    pub fn rests(&self) -> impl Iterator<Item = &Rests> {
        self.findings.iter().flat_map(|f| &f.rests)
    }

    /// Whether what it tells or asks is about this belief.
    pub fn about(&self, belief: &str) -> bool {
        self.rests().any(|r| r.belief == belief) || self.open.iter().any(|open| open == belief)
    }
}

impl Rests {
    /// Whether the belief is so much lower than when the words were written that they may say too much.
    pub fn fell(&self, now: f64) -> bool {
        self.then - now >= 0.05
    }
}

impl Belief {
    /// Whether the number, as a page writes it, is another than it was at `looked`.
    pub fn moved_after(&self, looked: At) -> bool {
        (100.0 * self.at(looked)).round() != (100.0 * self.now).round()
    }

    /// What it was at `looked`, or as it was first stated where that came later.
    pub fn at(&self, looked: At) -> f64 {
        let before = self.course.iter().take_while(|s| s.at <= looked).last();
        before.or(self.course.first()).map_or(self.now, |s| s.to)
    }
}

#[derive(Debug, Deserialize)]
pub struct Step {
    pub at: At,
    pub to: f64,
}

#[derive(Debug, Deserialize)]
pub struct Evidence {
    pub said: String,
    pub outcome: String,
    pub at: At,
    pub was: f64,
    pub now: f64,
    pub micropaper: Option<String>,
}

/// An open test, with what the belief would be if it held and if it failed.
#[derive(Debug, Deserialize)]
pub struct Test {
    pub on: String,
    pub line: String,
    pub experiment: String,
    pub held: f64,
    pub failed: f64,
}

#[derive(Debug, Deserialize)]
pub struct Goal {
    pub name: String,
    pub short: String,
    pub says: String,
    pub reach: Reach,
    /// The weakest first.
    pub parts: Vec<Leaf>,
}

/// Where a goal stands, and the lowest and the highest that open experiments could leave it at.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct Reach {
    pub low: f64,
    pub now: f64,
    pub high: f64,
}

#[derive(Debug, Deserialize)]
pub struct Leaf {
    pub short: String,
    pub belief: String,
    pub now: f64,
    pub tried: Tried,
}

/// Whether an open experiment could move it.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize)]
pub enum Tried {
    Experiments,
    Nothing,
}

#[derive(Debug, Deserialize)]
pub struct Experiment {
    pub name: String,
    pub short: String,
    pub says: String,
    pub state: State,
    /// The goal it works for, under which it stands.
    pub goal: String,
    /// The beliefs that it measures, or that would rise with it.
    pub beliefs: Vec<String>,
    /// What it can do to each goal; empty where it moves a belief that no goal reads.
    pub reach: Vec<GoalReach>,
}

#[derive(Debug, Deserialize)]
pub struct GoalReach {
    pub goal: String,
    pub reach: Reach,
}

#[derive(Debug, Deserialize)]
#[serde(tag = "type")]
pub enum State {
    Running { on: String, speaks: Vec<Speaks> },
    Read,
    Planned { hours: f64 },
}

/// A part of an experiment that is done at an hour, if it takes as long as the last one like it did.
#[derive(Debug, Deserialize)]
pub struct Speaks {
    pub what: String,
    pub at: At,
}

impl Experiment {
    pub fn page(&self) -> Page {
        Page::Experiment { goal: self.goal.clone(), name: self.name.clone() }
    }

    pub fn going(&self) -> bool {
        match self.state {
            State::Running { .. } | State::Read => true,
            State::Planned { .. } => false,
        }
    }
}

impl Sheet {
    pub fn micropaper(&self, name: &str) -> Option<&Micropaper> {
        self.micropapers.iter().find(|f| f.name == name)
    }

    pub fn belief(&self, name: &str) -> Option<&Belief> {
        self.beliefs.iter().find(|b| b.name == name)
    }

    pub fn goal(&self, name: &str) -> Option<&Goal> {
        self.goals.iter().find(|g| g.name == name)
    }

    pub fn experiment(&self, name: &str) -> Option<&Experiment> {
        self.experiments.iter().find(|x| x.name == name)
    }

    /// The experiment of an address, which names its goal too.
    pub fn experiment_under(&self, goal: &str, name: &str) -> Option<&Experiment> {
        self.experiment(name).filter(|x| x.goal == goal)
    }

    pub fn question(&self, name: &str) -> Option<&Question> {
        self.questions.iter().find(|q| q.name == name)
    }

    /// What `page` is called over its window; `None` where the project has no such thing.
    pub fn name(&self, page: &Page) -> Option<String> {
        let name = match page {
            Page::Today => "Today".into(),
            Page::Micropapers => "Micropapers".into(),
            Page::Beliefs => "Beliefs".into(),
            Page::Goals => "Goals".into(),
            Page::Question(name) => self.question(name).map(|_| "A question for you".into())?,
            Page::Micropaper(name) => self.micropaper(name)?.short.clone(),
            Page::Belief(name) => self.belief(name)?.short.clone(),
            Page::Goal(name) => self.goal(name)?.short.clone(),
            Page::Experiment { goal, name } => self.experiment_under(goal, name)?.short.clone(),
        };
        Some(name)
    }
}

/// The two files, each written beside this one: `sheet.py` writes the first from the ledger, and the second is invented.
pub static REAL: LazyLock<Sheet> = LazyLock::new(|| read(include_str!("real.json")));
pub static INVENTED: LazyLock<Sheet> = LazyLock::new(|| read(include_str!("invented.json")));

fn read(file: &str) -> Sheet {
    serde_json::from_str(file).expect("the test below reads both files")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every name that a page links is a thing of the same file, so no link of the trial leads nowhere.
    #[test]
    fn both_files_are_read_and_name_only_what_they_hold() {
        for sheet in [&*REAL, &*INVENTED] {
            for f in &sheet.micropapers {
                assert!(f.rests().all(|r| sheet.belief(&r.belief).is_some()), "{}", f.name);
                assert!(f.goals.iter().all(|g| sheet.goal(&g.goal).is_some()), "{}", f.name);
            }
            for b in &sheet.beliefs {
                assert!(b.goal.iter().all(|g| sheet.goal(g).is_some()), "{}", b.name);
                assert!(b.tests.iter().all(|t| sheet.experiment(&t.experiment).is_some()), "{}", b.name);
            }
            for x in &sheet.experiments {
                assert!(sheet.goal(&x.goal).is_some(), "{}", x.name);
                assert!(x.beliefs.iter().all(|b| sheet.belief(b).is_some()), "{}", x.name);
            }
            for g in &sheet.goals {
                assert!(g.parts.iter().all(|p| sheet.belief(&p.belief).is_some()), "{}", g.name);
                assert!(g.reach.low <= g.reach.now && g.reach.now <= g.reach.high, "{}", g.name);
            }
            assert!(sheet.questions.iter().all(|q| sheet.micropaper(&q.micropaper).is_some()));
        }
    }
}
