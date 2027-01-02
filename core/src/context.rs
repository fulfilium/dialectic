//! What a person needs to take a node of the store up: what it is for, what stands beside it, and the evidence beneath it
//! (docs/design.typ, "A node's context"). Of a run it is the tests it was launched for. `dialectic context NAME` and the page of a claim print this value, and so does
//! the page of one piece of evidence.

use std::collections::BTreeSet;

use crate::belief::{Effect, Moved};
use crate::record::{Claim, Evidence, Finding, Kind, Proposal, Remark, Rule, Run};
use crate::weighed::{Dated, Numbers, Weighed};
use crate::worth::OpenTest;

/// A name of the store, with what surrounds it.
#[derive(Clone, Debug)]
pub enum Node<'a> {
    /// A claim.
    Claim(Context<'a>),
    /// A piece of evidence.
    Evidence(Exhibit<'a>),
    /// A proposal, with the claims it would test or lift.
    Proposal(&'a Proposal, &'a [Remark], Vec<Context<'a>>),
    /// A run, by name, with the predictions it tests.
    Run(&'a str, &'a Run, Vec<Exhibit<'a>>),
    /// A finding, with what has been learned since it was written.
    Finding(&'a Finding, &'a Dated),
}

/// A claim with its surroundings.
#[derive(Clone, Debug)]
pub struct Context<'a> {
    /// Its name.
    pub name: &'a str,
    /// What it says.
    pub claim: &'a Claim,
    /// Its numbers.
    pub numbers: &'a Numbers,
    /// The claims on its way to the goal, its own parent first, the last one a claim that the goal names. It is empty for
    /// such a claim, and absent where no way leads to the goal.
    pub up: Option<Vec<&'a str>>,
    /// The claims right above it, the one that carries most of the goal first.
    pub above: Vec<Above<'a>>,
    /// The claims that serve it, the most useful first.
    pub beneath: Vec<&'a str>,
    /// The evidence that moved its belief, the latest first. A claim composed of others has no evidence of its own.
    pub moved: Vec<Exhibit<'a>>,
    /// The evidence that did not, the latest first: a second result of one group, say, or a withdrawn test.
    pub idle: Vec<Exhibit<'a>>,
    /// Its open tests, the most urgent first.
    pub open: Vec<Exhibit<'a>>,
    /// What later records say of it.
    pub remarks: &'a [Remark],
}

/// A claim right above another.
#[derive(Clone, Debug)]
pub struct Above<'a> {
    /// Its name.
    pub parent: &'a str,
    /// How the claim beneath bears on it.
    pub edge: Edge,
    /// The other claims that bear on it in the same way, the most useful first.
    pub siblings: Vec<&'a str>,
}

/// How a claim bears on one above it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Edge {
    /// It serves the claim, with this weight.
    Serves(f64),
    /// The claim is composed of it, by this rule.
    Part(Rule),
}

impl Edge {
    /// The share of the usefulness above that it carries.
    fn weight(self) -> f64 {
        match self {
            Edge::Serves(weight) => weight,
            Edge::Part(Rule::All | Rule::Any) => 1.0,
        }
    }
}

/// A piece of evidence with what the store says of it.
#[derive(Clone, Debug)]
pub struct Exhibit<'a> {
    /// The claim it bears on.
    pub claim: &'a str,
    /// Its record.
    pub evidence: &'a Evidence,
    /// What it does.
    pub stands: Stands<'a>,
    /// The runs launched to read it, by name: who launched one has taken the test.
    pub runs: Vec<(&'a str, &'a Run)>,
    /// What later records say of it.
    pub remarks: &'a [Remark],
}

/// What a piece of evidence does to the belief in its claim.
#[derive(Clone, Copy, Debug)]
pub enum Stands<'a> {
    /// It was read: this step of the belief.
    Read(&'a Moved),
    /// It is an open test.
    Open(&'a OpenTest),
    /// It was withdrawn, or two outcomes of it were written apart, so it does nothing.
    Aside,
}

impl<'a> Node<'a> {
    /// The node called `name`, if the store holds a claim, a piece of evidence, a proposal, a run or a finding of that name.
    pub fn of(read: &'a Weighed, name: &str) -> Option<Node<'a>> {
        if let Some(context) = Context::of(read, name) {
            return Some(Node::Claim(context));
        }
        if let Some((name, proposal)) = read.tree.proposals.get_key_value(name) {
            let claims: BTreeSet<&str> = proposal
                .tests
                .iter()
                .map(|test| test.claim.as_str())
                .chain(proposal.lifts.iter().map(|(claim, _)| claim.as_str()))
                .collect();
            let contexts = claims.into_iter().filter_map(|claim| Context::of(read, claim)).collect();
            return Some(Node::Proposal(proposal, remarks(read, name), contexts));
        }
        if let Some((name, run)) = read.tree.runs.get_key_value(name) {
            let tests = run.tests.iter().filter_map(|test| Exhibit::of(read, test)).collect();
            return Some(Node::Run(name, run, tests));
        }
        if let Some((dated, finding)) =
            read.findings.iter().find(|dated| dated.name == name).map(|dated| (dated, &read.tree.findings[name]))
        {
            return Some(Node::Finding(finding, dated));
        }
        Exhibit::of(read, name).map(Node::Evidence)
    }
}

impl<'a> Context<'a> {
    /// The context of the claim `name`, if there is one.
    pub fn of(read: &'a Weighed, name: &str) -> Option<Context<'a>> {
        let (name, claim) = read.tree.claims.get_key_value(name)?;
        let mut evidence = Exhibit::under(read, name);
        evidence.reverse();
        let (mut open, read_or_aside): (Vec<_>, Vec<_>) =
            evidence.into_iter().partition(|e| matches!(e.stands, Stands::Open(_)));
        let price = |e: &Exhibit<'_>| match e.stands {
            Stands::Open(test) => test.price,
            Stands::Read(_) | Stands::Aside => f64::INFINITY,
        };
        open.sort_by(|a, b| price(a).total_cmp(&price(b)).then_with(|| a.evidence.id.cmp(&b.evidence.id)));
        let (moved, idle) = Vec::into_iter(read_or_aside)
            .partition(|e: &Exhibit<'_>| matches!(e.stands, Stands::Read(step) if step.effect == Effect::Moved));
        Some(Context {
            name,
            claim,
            numbers: &read.claims[name],
            up: way(read, name, &mut BTreeSet::new()),
            above: above(read, name),
            beneath: serving(read, name),
            moved,
            idle,
            open,
            remarks: remarks(read, name),
        })
    }

    /// The claims right above it that are not on its way to the goal.
    pub fn aside(&self) -> impl Iterator<Item = &Above<'a>> {
        self.above.iter().filter(|above| self.up.iter().flatten().all(|on| *on != above.parent))
    }
}

impl<'a> Exhibit<'a> {
    /// The evidence of the claim `name`, the earliest first, which is the order of the belief's course.
    pub fn under(read: &'a Weighed, name: &str) -> Vec<Exhibit<'a>> {
        let claim = read.tree.claims.get_key_value(name);
        let exhibits = claim.into_iter().flat_map(|(name, claim)| own(claim).iter().map(|e| exhibit(read, name, e)));
        let mut under: Vec<Exhibit<'a>> = exhibits.collect();
        under.sort_by(|a, b| (a.evidence.at, &a.evidence.id).cmp(&(b.evidence.at, &b.evidence.id)));
        under
    }

    /// The piece of evidence `id`, if there is one.
    pub fn of(read: &'a Weighed, id: &str) -> Option<Exhibit<'a>> {
        read.tree.claims.iter().find_map(|(name, claim)| {
            let evidence = own(claim).iter().find(|e| e.id == id)?;
            Some(exhibit(read, name, evidence))
        })
    }
}

fn own(claim: &Claim) -> &[Evidence] {
    match &claim.kind {
        Kind::Leaf(leaf) => &leaf.evidence,
        Kind::Parent(_) => &[],
    }
}

fn exhibit<'a>(read: &'a Weighed, claim: &'a str, evidence: &'a Evidence) -> Exhibit<'a> {
    let step = read.claims[claim].course.iter().find(|step| step.evidence.id == evidence.id).map(Stands::Read);
    let tests = read.tests.iter().filter(|of| of.claim == claim).flat_map(|of| of.rows());
    let open = tests.into_iter().find(|test| test.evidence.id == evidence.id).map(Stands::Open);
    let runs = read.tree.runs.iter().filter(|(_, run)| run.tests.contains(&evidence.id));
    Exhibit {
        claim,
        evidence,
        stands: step.or(open).unwrap_or(Stands::Aside),
        runs: runs.map(|(name, run)| (name.as_str(), run)).collect(),
        remarks: remarks(read, &evidence.id),
    }
}

/// What later records say of the record `name`.
pub fn remarks<'a>(read: &'a Weighed, name: &str) -> &'a [Remark] {
    read.tree.remarks.get(name).map_or(&[], Vec::as_slice)
}

/// The claims that serve `parent`, the most useful first.
fn serving<'a>(read: &'a Weighed, parent: &str) -> Vec<&'a str> {
    let serves = |child: &str| read.tree.serves.iter().any(|s| s.parent == parent && s.child == child);
    read.by_usefulness.iter().map(String::as_str).filter(|child| serves(child)).collect()
}

fn above<'a>(read: &'a Weighed, name: &str) -> Vec<Above<'a>> {
    let served = read.tree.serves.iter().filter(|s| s.child == name);
    let served = served.map(|s| (s.parent.as_str(), Edge::Serves(s.weight), serving(read, &s.parent)));
    let composed = read.tree.claims.iter().filter_map(|(whole, claim)| match &claim.kind {
        Kind::Parent(parent) if parent.parts.iter().any(|part| part == name) => {
            let parts = read.by_usefulness.iter().filter(|other| parent.parts.contains(other));
            Some((whole.as_str(), Edge::Part(parent.rule), parts.map(String::as_str).collect()))
        }
        Kind::Parent(_) | Kind::Leaf(_) => None,
    });
    let mut all: Vec<Above<'a>> = served
        .chain(composed)
        .map(|(parent, edge, around): (_, _, Vec<&str>)| Above {
            parent,
            edge,
            siblings: around.into_iter().filter(|other| *other != name).collect(),
        })
        .collect();
    let carries = |above: &Above<'_>| above.edge.weight() * read.claims[above.parent].usefulness;
    all.sort_by(|a, b| carries(b).total_cmp(&carries(a)).then_with(|| a.parent.cmp(b.parent)));
    all
}

/// The way from `name` to a claim that the goal names, through the parent that carries most of the goal where several lead
/// there. A claim can serve one that it is composed of, so `tried` holds the claims whose ways were looked at.
fn way<'a>(read: &'a Weighed, name: &'a str, tried: &mut BTreeSet<&'a str>) -> Option<Vec<&'a str>> {
    if read.tree.delivers.contains_key(name) {
        return Some(Vec::new());
    }
    if !tried.insert(name) {
        return None;
    }
    above(read, name).into_iter().find_map(|above| {
        let further = way(read, above.parent, tried)?;
        Some([vec![above.parent], further].concat())
    })
}
