//! The page as a browser drives it, over the worked example: the store in `example/store`, which the commands of
//! `../examples/heat_pump.console` wrote. The page's numbers must be the ones that file shows the command line printing.

use std::path::{Path, PathBuf};

use dialectic_page::{Page, Place};
use serde_json::{Value, json};
use viewtree::dom::{Dom, Shape};
use viewtree::host::Host;
use viewtree::patch::{self, ROOT};

const BASE: &str = "https://example.org/";

fn here(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

struct Browser {
    host: Host<Page>,
    dom: Dom,
    asked: usize,
}

impl Browser {
    fn open(hash: &str) -> Browser {
        let flags = json!({"base": BASE, "hash": hash}).to_string();
        let (host, first) = Host::<Page>::start(&flags).expect("flags");
        let mut browser = Browser { host, dom: Dom::default(), asked: 0 };
        browser.paint(Some(first));
        browser.serve();
        browser
    }

    fn paint(&mut self, bytes: Option<Vec<u8>>) {
        if let Some(bytes) = bytes {
            self.dom.apply(&patch::decode(&bytes).expect("patches read back"));
        }
    }

    /// Serves every file the page asks for, until it asks for no more.
    fn serve(&mut self) {
        loop {
            let effects: Vec<Value> = serde_json::from_str(&self.host.effects().expect("effects")).expect("JSON");
            let gets: Vec<&Value> = effects.iter().filter(|e| e["type"] == "Get").collect();
            if gets.is_empty() {
                return;
            }
            for get in gets {
                self.asked += 1;
                let path = get["path"].as_str().and_then(|url| url.strip_prefix(BASE)).expect("the page's own host");
                let body = std::fs::read(here("example").join(path)).expect(path);
                let answered = json!({"type": "Answered", "ask": get["ask"]}).to_string();
                let bytes = self.host.reply(&answered, body).expect("a reply");
                self.paint(bytes);
            }
        }
    }

    fn go(&mut self, hash: &str) {
        let told = json!({"type": "Context", "base": BASE, "hash": hash}).to_string();
        let bytes = self.host.input(&told).expect("an input");
        self.paint(bytes);
        self.serve();
    }

    fn text(&self, id: u32) -> String {
        match &self.dom.nodes[&id] {
            Shape::Text(words) => words.clone(),
            _ => self.dom.kids.get(&id).into_iter().flatten().map(|kid| self.text(*kid) + "\n").collect(),
        }
    }

    fn page(&self) -> String {
        self.dom.kids[&ROOT].iter().map(|id| self.text(*id)).collect()
    }

    /// Where each item of a list leads, in page order.
    fn links(&self) -> Vec<String> {
        let mut ids = Vec::new();
        self.dom.ids(ROOT, &mut ids);
        let to = |id: u32| match &self.dom.nodes[&id] {
            Shape::Element { attrs, .. } if attrs.get("class").is_some_and(|c| c.contains("item-open")) => {
                attrs.get("href").cloned()
            }
            _ => None,
        };
        ids.into_iter().filter_map(to).collect()
    }

    /// The words under each element of this class, in page order.
    fn all(&self, class: &str) -> Vec<String> {
        let mut ids = Vec::new();
        self.dom.ids(ROOT, &mut ids);
        let has = |id: &u32| {
            matches!(&self.dom.nodes[id], Shape::Element { attrs, .. }
            if attrs.get("class").is_some_and(|c| c.split(' ').any(|word| word == class)))
        };
        ids.into_iter().filter(has).map(|id| self.text(id).trim().to_owned()).collect()
    }
}

/// The rows of the last table that `dialectic show` prints in the example: each claim with its belief, where it is one number.
fn golden() -> Vec<(String, f64)> {
    let example = std::fs::read_to_string(here("../examples/heat_pump.console")).expect("the example");
    let (_, last) = example.rsplit_once("\nclaim    ").expect("a table");
    let rows = last.lines().skip(1).take_while(|line| !line.starts_with("goal:"));
    rows.filter_map(|row| {
        let mut words = row.split_whitespace();
        Some((words.next()?.to_owned(), words.next()?.parse().ok()?))
    })
    .collect()
}

#[test]
fn the_page_says_what_the_command_line_prints() {
    let mut browser = Browser::open("");
    let home = browser.page();
    for words in [
        "The goal",
        "The learned controller uses less energy",
        "What moved a belief last",
        "What to test next",
        "Every claim (11)",
    ] {
        assert!(home.contains(words), "{words} is not in\n{home}");
    }
    let rows = home.matches("The learned controller uses less energy than the stock thermostat").count();
    assert_eq!(
        rows, 2,
        "a claim stands once in a list: among the goal's, and among what moved last, by its three results"
    );
    assert!(home.contains("0.30 to 0.90 by 3 results, last 25 September"), "{home}");
    let asked = browser.asked;

    browser.go("#claims");
    let (claims, facts) = (browser.links(), browser.all("item-facts"));
    assert_eq!(claims.len(), 11);
    let golden = golden();
    assert_eq!(golden.len(), 10, "one claim of the eleven is composed, and its belief is an interval");
    for (name, belief) in golden {
        let at = claims.iter().position(|link| *link == format!("#claim.{name}")).expect(&name);
        let shown: f64 = facts[at].rsplit(", ").next().and_then(|b| b.parse().ok()).expect(&facts[at]);
        assert!((shown - belief).abs() < 0.0056, "{name}: the page says {shown} and the command line {belief}");
    }

    // A result of a lineage that has counted already, and a claim that the goal does not name.
    browser.go("#claim.saves_energy");
    assert!(
        browser
            .page()
            .contains("The observation on 27 September came out for the claim, but counts with an earlier result")
    );
    // A claim leads to its evidence, and the evidence back to its claim.
    assert!(browser.page().contains("cold-1, in cold: 0.63 to 0.90"));
    assert!(browser.links().contains(&"#evidence.A".to_owned()));
    browser.go("#evidence.A");
    let page = browser.page();
    for words in
        ["came out for the claim: from 0.30 to 0.46", "it should hold 8 times in 10", "It held.", "by engineer"]
    {
        assert!(page.contains(words), "{words} is not in\n{page}");
    }
    assert_eq!(browser.links(), ["#claim.saves_energy"]);
    browser.go("#claim.one_number");
    assert_eq!(
        browser.links(),
        ["#claim.few_real_days", "#claim.attic"],
        "its way to the goal, and what stands beside it"
    );
    browser.go("#claim.worth_it");
    assert!(browser.all("facts")[0].ends_with("As things stand, it adds next to nothing to the goal."));

    // The same objects read at another instant, and without a writer: the numbers of the example's earlier tables.
    browser.go("#claim.saves_energy?at=2026-09-11T00:00:00");
    assert_eq!(browser.all("sure")[0], "About as likely as not, 0.46");
    assert!(browser.page().contains("The savings come from a lower set point"), "the rival stands beside the claim");
    browser.go("#claim.trains_in_an_hour?at=2026-09-21T00:00:00");
    assert_eq!(browser.all("sure")[0], "Likely, 0.77");
    browser.go("#claim.trains_in_an_hour?at=2026-09-21T00:00:00&without=assistant");
    assert_eq!(browser.all("sure")[0], "About as likely as not, 0.40");
    assert_eq!(browser.asked, asked, "another reading of one store fetches nothing");

    for (hash, words) in [
        ("#nowhere", "This page has no nowhere."),
        ("#claim.none", "This store holds no claim none"),
        ("#evidence.none", "This store holds no evidence none"),
    ] {
        browser.go(hash);
        assert!(browser.all("refused")[0].starts_with(words), "{hash}: {:?}", browser.all("refused"));
    }
}

/// An address that names no place leaves the reading as it was, also while the store is on its way.
#[test]
fn a_page_comes_back_from_an_address_that_names_no_place() {
    let home = Browser::open("").page();
    for before in ["#nowhere", "#?at=2026-09-11T00:00:00"] {
        let mut browser = Browser::open(before);
        for hash in ["#nowhere", "#"] {
            browser.go(hash);
        }
        assert_eq!(browser.page(), home, "after {before}");
    }
}

#[test]
fn an_address_is_read_as_it_is_written() {
    for hash in [
        "#",
        "#claims",
        "#evidence.A?without=a",
        "#claim.warm?store=gh:owner/repo/dir&at=2026-09-11T00:00:00&without=a&without=b",
    ] {
        assert_eq!(Place::read(hash).expect(hash).to_string(), hash);
    }
    for hash in ["#claim", "#?at=yesterday", "#?colour=red"] {
        assert!(Place::read(hash).is_err(), "{hash}");
    }
}

/// AGENTS.md, "Rules for the page", rule 7.
#[test]
fn the_page_stays_small() {
    for (dir, most) in [("src", 550), ("web", 100)] {
        let files = std::fs::read_dir(here(dir)).expect(dir).map(|entry| entry.expect("an entry").path());
        let lines: usize = files.map(|file| std::fs::read_to_string(file).expect("text").lines().count()).sum();
        assert!(lines <= most, "page/{dir} has {lines} lines and may have {most}: something moves out");
    }
}
