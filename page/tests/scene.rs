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
    for words in ["The goal", "Saves energy", "What moved a belief last", "What to test next", "Every claim (11)"] {
        assert!(home.contains(words), "{words} is not in\n{home}");
    }
    assert!(!home.contains("warm-week"), "evidence that moved no belief is not among what moved one");
    let asked = browser.asked;

    browser.go("#claims");
    let (titles, facts) = (browser.all("item-title"), browser.all("item-facts"));
    assert_eq!(titles.len(), 11);
    let golden = golden();
    assert_eq!(golden.len(), 10, "one claim of the eleven is composed, and its belief is an interval");
    for (name, belief) in golden {
        let at = titles.iter().position(|t| t.to_lowercase().replace(' ', "_") == name).expect(&name);
        let shown: f64 = facts[at].split([',', ';']).next().and_then(|b| b.parse().ok()).expect(&facts[at]);
        assert!((shown - belief).abs() < 0.0056, "{name}: the page says {shown} and the command line {belief}");
    }

    // The same objects read at another instant, and without a writer: the numbers of the example's earlier tables.
    browser.go("#claim.saves_energy?at=2026-09-11T00:00:00");
    assert_eq!(browser.all("facts")[0], "0.46, about as likely as not; 0.35 in the next cell");
    assert!(browser.page().contains("the savings come from a lower set point"), "the rival stands beside the claim");
    browser.go("#claim.trains_in_an_hour?at=2026-09-21T00:00:00");
    assert_eq!(browser.all("facts")[0], "0.77, likely; 0.52 in the next cell");
    browser.go("#claim.trains_in_an_hour?at=2026-09-21T00:00:00&without=assistant");
    assert_eq!(browser.all("facts")[0], "0.40, about as likely as not; 0.40 in the next cell");
    assert_eq!(browser.asked, asked, "another reading of one store fetches nothing");

    for (hash, words) in [("#nowhere", "This page has no nowhere."), ("#claim.none", "This store holds no claim none")]
    {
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
    for hash in ["#", "#claims", "#claim.warm?store=gh:owner/repo/dir&at=2026-09-11T00:00:00&without=a&without=b"] {
        assert_eq!(Place::read(hash).expect(hash).to_string(), hash);
    }
    for hash in ["#claim", "#?at=yesterday", "#?colour=red"] {
        assert!(Place::read(hash).is_err(), "{hash}");
    }
}

/// AGENTS.md, "Rules for the page", rule 7.
#[test]
fn the_page_stays_small() {
    for (dir, most) in [("src", 500), ("web", 100)] {
        let files = std::fs::read_dir(here(dir)).expect(dir).map(|entry| entry.expect("an entry").path());
        let lines: usize = files.map(|file| std::fs::read_to_string(file).expect("text").lines().count()).sum();
        assert!(lines <= most, "page/{dir} has {lines} lines and may have {most}: something moves out");
    }
}
