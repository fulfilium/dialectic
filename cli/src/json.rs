//! What a program reads: a reading, or what surrounds one name, as JSON. Each value of the library has one function here
//! and so one form, whichever command prints it.

use dialectic::Weighed;
use dialectic::belief::Effect;
use dialectic::bounds::Interval;
use dialectic::context::{Above, Context, Edge, Exhibit, Node, Stands, remarks};
use dialectic::finding::{Drawing, Drawn, draw};
use dialectic::grade::{Rated, grade};
use dialectic::plan::{DISCOUNT, Ranked, plan};
use dialectic::record::{
    Bearing, Concern, Correlation, Directness, End, Evidence, Film, Forecast, Informativeness, Kind, Leaf, Mark,
    Measurement, Outcome, Parent, Proposal, Reach, Remark, Rule, Run, Scope, Section, Source, State, Status, Written,
};
use dialectic::scale::Likelihood;
use dialectic::weighed::Dated;
use prodrome_fpl::fpl::iso;
use serde_json::{Value, json};

/// `json`: the reading, with each number at full precision.
pub fn reading(read: &Weighed, untrusted: &[&str]) -> Value {
    let tree = &read.tree;
    let goal = read.goal.as_ref().map(|(term, value)| json!({"term": dialectic::print_term(term), "value": value}));
    let ranked = plan(read, DISCOUNT);
    let serves = tree.serves.iter().map(|s| json!({"child": s.child, "parent": s.parent, "weight": s.weight}));
    let body = json!({
        "goal": goal,
        "claims": tree.claims.keys().map(|name| claim(read, name)).collect::<Value>(),
        "serves": serves.collect::<Value>(),
        "proposals": tree.proposals.iter().map(|(name, of)| proposal(read, &ranked, name, of)).collect::<Value>(),
        "runs": tree.runs.iter().map(|(name, of)| run(name, of)).collect::<Value>(),
        "micropapers": read.micropapers.iter().map(|dated| micropaper(read, dated)).collect::<Value>(),
    });
    with(header(read, untrusted), body)
}

/// `context --json`: a claim, a piece of evidence, a proposal or a run, in the form that it has in `reading`, and what
/// surrounds it.
pub fn node(read: &Weighed, name: &str, node: &Node<'_>, untrusted: &[&str]) -> Value {
    let body = match node {
        Node::Claim(context) => surrounded(read, context),
        Node::Evidence(exhibit) => json!({"evidence": evidence(exhibit)}),
        Node::Micropaper(_, dated) => json!({"micropaper": micropaper(read, dated)}),
        Node::Run(name, of, tests) => {
            json!({"run": run(name, of), "tests": tests.iter().map(evidence).collect::<Value>()})
        }
        Node::Proposal(of, _, claims) => json!({
            "proposal": proposal(read, &plan(read, DISCOUNT), name, of),
            "surroundings": claims.iter().map(|context| surrounded(read, context)).collect::<Value>(),
        }),
    };
    with(header(read, untrusted), body)
}

/// The fields of both objects.
fn with(mut object: Value, more: Value) -> Value {
    for (field, value) in more.as_object().expect("json! made an object") {
        object[field] = value.clone();
    }
    object
}

fn header(read: &Weighed, untrusted: &[&str]) -> Value {
    json!({"at": iso(read.tree.at), "untrusted": untrusted})
}

fn surrounded(read: &Weighed, context: &Context<'_>) -> Value {
    json!({
        "claim": claim(read, context.name),
        "way_to_goal": context.up,
        "above": context.above.iter().map(above).collect::<Value>(),
        "beneath": context.beneath,
    })
}

fn above(above: &Above<'_>) -> Value {
    let edge = match above.edge {
        Edge::Serves(weight) => json!({"serves": weight}),
        Edge::Part(of) => json!({"part": rule(of)}),
    };
    with(json!({"claim": above.parent, "siblings": above.siblings}), edge)
}

fn claim(read: &Weighed, name: &str) -> Value {
    let (claim, numbers) = (&read.tree.claims[name], &read.claims[name]);
    let kind = match &claim.kind {
        Kind::Leaf(leaf) => tested(read, name, leaf),
        Kind::Parent(parent) => composed(parent, numbers.confidence),
    };
    let common = json!({
        "name": name,
        "says": claim.says,
        "written": written(&claim.written),
        "belief": interval(numbers.belief),
        "likelihood": numbers.belief.point.map(|p| Likelihood::of(p).to_string()),
        "next_cell": interval(numbers.next),
        "confidence": numbers.confidence.word().to_string(),
        "usefulness": numbers.usefulness,
        "remarks": remarks(read, name).iter().map(remark).collect::<Value>(),
    });
    with(common, kind)
}

fn tested(read: &Weighed, name: &str, leaf: &Leaf) -> Value {
    let reach = match leaf.reach {
        Reach::Tested => "tested",
        Reach::Most => "most",
    };
    json!({
        "kind": "tested",
        "prior": leaf.prior.p,
        "prior_by": leaf.prior.by,
        "why": leaf.prior.why,
        "cells": leaf.cells,
        "reach": reach,
        "tested_pools": read.claims[name].confidence.tested(),
        "scope_pools": read.claims[name].confidence.settings(),
        "grade": grade(leaf).to_string(),
        "evidence": Exhibit::under(read, name).iter().map(evidence).collect::<Value>(),
    })
}

fn composed(parent: &Parent, confidence: Rated) -> Value {
    let correlation = match parent.correlation {
        Correlation::Unmarked => "unmarked",
        Correlation::Independent => "independent",
        Correlation::Correlated => "correlated",
    };
    // The counts are those of the part that gives the confidence, and stand under a name that says so.
    let weakest = json!({"tested_pools": confidence.tested(), "scope_pools": confidence.settings()});
    json!({
        "kind": "composed",
        "rule": rule(parent.rule),
        "correlation": correlation,
        "parts": parent.parts,
        "weakest_part": weakest,
    })
}

fn evidence(exhibit: &Exhibit<'_>) -> Value {
    let e = exhibit.evidence;
    let common = json!({
        "id": e.id,
        "claim": exhibit.claim,
        "cell": e.cell,
        "pool": e.pool,
        "group": e.group,
        "lineage": e.lineage,
        "units": e.units,
        "at": iso(e.at),
        "written": written(&e.written),
        "indirect": e.directness == Directness::Indirect,
        "uninformative": e.informativeness == Informativeness::Uninformative,
        "concerns": e.concerns.iter().copied().map(concern).collect::<Value>(),
        "runs": exhibit.runs.iter().map(|(name, of)| run(name, of)).collect::<Value>(),
        "remarks": exhibit.remarks.iter().map(remark).collect::<Value>(),
    });
    with(with(common, source(e)), stands(exhibit.stands))
}

fn source(evidence: &Evidence) -> Value {
    let prediction = match &evidence.source {
        Source::Reading(ratio) => return json!({"kind": "reading", "outcome": "read", "ratio": ratio.label()}),
        Source::Paper(ratio, of) => {
            return json!({"kind": "paper", "outcome": "read", "ratio": ratio.label(), "scope": scope(*of)});
        }
        Source::Prediction(prediction) => prediction,
    };
    let forecast = match prediction.forecast {
        Forecast::Stated { held_if_claim, held_if_rival } => {
            json!({"held_if_claim": held_if_claim, "held_if_rival": held_if_rival})
        }
        Forecast::Unstated(ratio) => json!({"ratio": ratio.label()}),
    };
    let read = prediction.read.iter().map(|(by, of)| with(json!({"written": written(by)}), outcome(*of)));
    let common = json!({"kind": "prediction", "rival": prediction.rival, "read": read.collect::<Value>()});
    with(with(common, forecast), outcome(prediction.outcome))
}

fn outcome(outcome: Outcome) -> Value {
    match outcome {
        Outcome::Open => json!({"outcome": "open"}),
        Outcome::Held => json!({"outcome": "held"}),
        Outcome::Failed => json!({"outcome": "failed"}),
        Outcome::Runs { held, failed } => json!({"outcome": "counted", "held": held, "failed": failed}),
        Outcome::Void => json!({"outcome": "withdrawn"}),
        Outcome::Contested => json!({"outcome": "contested"}),
    }
}

/// What the evidence does to the belief. A withdrawn or a contested prediction does nothing, as its outcome says.
fn stands(stands: Stands<'_>) -> Value {
    match stands {
        Stands::Read(step) => {
            let effect = match step.effect {
                Effect::Moved => "moved",
                Effect::Neutral => "neutral",
                Effect::StandIn => "stand_in",
                Effect::Repeated => "repeated",
                Effect::Certain => "certain",
            };
            json!({"from": step.from, "to": step.to, "effect": effect})
        }
        Stands::Open(test) => json!({"movement": test.movement, "price": test.price}),
        Stands::Aside => json!({}),
    }
}

fn proposal(read: &Weighed, ranked: &[Ranked<'_>], name: &str, proposal: &Proposal) -> Value {
    let status = match proposal.status {
        Status::Open => "open",
        Status::Done => "done",
        Status::Dropped => "dropped",
        Status::Contested => "contested",
    };
    let worth = read.worths[name];
    let rank = ranked.iter().find(|ranked| ranked.name == name);
    json!({
        "name": name,
        "says": proposal.intent,
        "status": status,
        "cost": proposal.cost,
        "works": proposal.works,
        "tests": proposal.tests.iter().map(bearing).collect::<Value>(),
        "lifts": proposal.lifts.iter().map(|(claim, by)| json!({"claim": claim, "by": by})).collect::<Value>(),
        "value": worth.value,
        "information": worth.information,
        "adoption": worth.adoption,
        "progress": worth.progress,
        "index": rank.map(|rank| rank.index),
        "startable": rank.is_some_and(|rank| rank.waiting.is_empty()),
        "chain": rank.map_or(&[][..], |rank| &rank.chain),
        "requires": proposal.requires,
        "remarks": remarks(read, name).iter().map(remark).collect::<Value>(),
    })
}

fn bearing(test: &Bearing) -> Value {
    json!({
        "claim": test.claim,
        "held_if_claim": test.held_if_claim,
        "held_if_rival": test.held_if_rival,
        "adopt": test.adopt,
    })
}

fn run(name: &str, run: &Run) -> Value {
    let state = match &run.state {
        State::Going => json!({"state": "going"}),
        State::Ended { end, written: by } => {
            let (word, why) = match end {
                End::Well => ("well", None),
                End::Failed(why) => ("failed", Some(why.as_str())),
                End::Lost(why) => ("lost", Some(why.as_str())),
            };
            json!({"state": word, "why": why, "ended": written(by)})
        }
    };
    let common = json!({
        "name": name,
        "command": run.command,
        "written": written(&run.written),
        "tests": run.tests,
        "measurements": run.measurements.iter().map(measurement).collect::<Value>(),
        "films": run.films.iter().map(film).collect::<Value>(),
    });
    with(common, state)
}

fn film(film: &Film) -> Value {
    json!({
        "sha256": film.sha256.to_hex(),
        "bytes": film.bytes.get(),
        "wide": film.wide.get(),
        "high": film.high.get(),
        "shows": film.shows.as_str(),
    })
}

/// A micropaper with its sections in order, each picture as it is drawn.
fn micropaper(read: &Weighed, dated: &Dated) -> Value {
    let of = &read.tree.micropapers[&dated.name];
    let picture = |picture| drawing(draw(picture, &read.tree.runs));
    let sections = of.sections().zip(&dated.sections).map(|(section, since)| {
        let learned = json!({"newer": since.newer.map(iso)});
        match section {
            Section::Finding(finding) => with(
                json!({
                    "kind": "finding",
                    "name": finding.name,
                    "says": finding.says.as_str(),
                    "claims": finding.claims.iter().map(String::as_str).collect::<Value>(),
                    "picture": picture(&finding.picture),
                    "written": written(&finding.written),
                    "shifted": since.shifted.iter().map(|s| {
                        json!({"claim": s.claim, "then": interval(s.then), "now": interval(s.now)})
                    }).collect::<Value>(),
                }),
                learned,
            ),
            Section::Telling(telling) => with(
                json!({
                    "kind": "telling",
                    "heading": telling.heading.as_str(),
                    "words": telling.words.as_str(),
                    "pictures": telling.pictures.iter().map(picture).collect::<Value>(),
                    "written": written(&telling.written),
                }),
                learned,
            ),
        }
    });
    json!({
        "name": dated.name,
        "title": of.title.as_str(),
        "asks": of.asks.as_str(),
        "sections": sections.collect::<Value>(),
        "claims": of.claims(),
        "builds_on": of.builds_on.iter().map(|on| on.as_str()).collect::<Value>(),
        "written": written(&of.written),
    })
}

fn drawing(drawing: Drawing<'_>) -> Value {
    let number = |number: Drawn<'_>| with(json!({"run": number.run}), measurement(number.measurement));
    match drawing {
        Drawing::Number { before, number: drawn, after } => {
            json!({"kind": "number", "before": before, "number": number(drawn), "after": after})
        }
        Drawing::Bars(bars) => {
            let bars = bars
                .iter()
                .map(|bar| with(json!({"label": bar.label.as_str(), "share": bar.share}), number(bar.number)));
            json!({"kind": "bars", "bars": bars.collect::<Value>()})
        }
        Drawing::Apart(rows) => {
            let rows = rows.iter().map(|(label, drawn)| with(json!({"label": label.as_str()}), number(*drawn)));
            json!({"kind": "apart", "numbers": rows.collect::<Value>()})
        }
        Drawing::Film { run, film: of } => with(json!({"kind": "film", "run": run}), film(of)),
        Drawing::Unread => json!({"kind": "unread"}),
    }
}

fn measurement(measurement: &Measurement) -> Value {
    let of = &measurement.of;
    json!({
        "object": measurement.object.to_hex(),
        "name": of.quantity.as_str(),
        "value": of.value.get(),
        "unit": of.unit.as_str(),
        "on": of.on.as_str(),
        "written": written(&measurement.written),
        "replaces": measurement.replaces.iter().map(self::measurement).collect::<Value>(),
    })
}

fn remark(remark: &Remark) -> Value {
    let mark = match remark.mark {
        Mark::Tuned => "tuned",
        Mark::Indirect => "indirect",
        Mark::Uninformative => "uninformative",
        Mark::Withdrawn => "withdrawn",
        Mark::Most => "most",
        Mark::Closed => "closed",
    };
    json!({"mark": mark, "why": remark.why, "written": written(&remark.written)})
}

fn written(written: &Written) -> Value {
    json!({"by": written.by, "at": iso(written.at)})
}

fn interval(interval: Interval) -> Value {
    json!({"low": interval.low, "high": interval.high, "point": interval.point})
}

fn rule(rule: Rule) -> &'static str {
    match rule {
        Rule::All => "all",
        Rule::Any => "any",
    }
}

fn concern(concern: Concern) -> &'static str {
    match concern {
        Concern::Asymmetric => "asymmetric",
        Concern::Selective => "selective",
    }
}

fn scope(scope: Scope) -> &'static str {
    match scope {
        Scope::Same => "same",
        Scope::Near => "near",
        Scope::Far => "far",
    }
}
