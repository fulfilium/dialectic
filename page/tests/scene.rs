//! The page as a browser drives it, over the worked example: the store in `example/store`, which the commands of
//! `../examples/heat_pump.console` wrote. The page's numbers must be the ones that file shows the command line printing.

use std::path::{Path, PathBuf};

use dialectic_app::{Came, Fetched, Page, Part, Reader, Row, Shown, To};
use dialectic_page::Desk;
use serde_json::Value;
use tiles::{Address, Px, Size};
use tileshost::{Beside, Desk as _, Followed, Front, HomeStands, Press};
use viewtree::dom::{Dom, Shape};
use viewtree::host::Host;
use viewtree::patch::{self, ROOT};

fn here(path: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join(path)
}

/// What a fetch of the example store gives.
fn fetched() -> Fetched {
    let objects = std::fs::read_dir(here("example/store/objects")).expect("the store");
    let objects = objects.map(|entry| {
        let path = entry.expect("an entry").path();
        let name = path.file_stem().and_then(|name| name.to_str()).expect("a name").to_owned();
        (name, std::fs::read_to_string(&path).expect("an object"))
    });
    Fetched { store: None, came: Came::Objects { objects: objects.collect(), missing: 0 } }
}

/// The desktop of a document opened at `address`, in a window of this size, with the store read.
fn open(address: &str, (w, h): (u32, u32)) -> Desk {
    let mut desk = Desk::open(None, address);
    desk.stage.room(Size { w: Px(w), h: Px(h) }, HomeStands::Nowhere);
    desk.stage.arrives(address, None, Front::Windows);
    assert_eq!(desk.wanted(), [None], "{address}: the store beside the page");
    desk.posted(fetched());
    desk
}

/// One page as it is drawn.
struct Drawn {
    dom: Dom,
}

impl Drawn {
    fn of(desk: &Desk, address: &str) -> Drawn {
        let flags = serde_json::to_string(&desk.told(&Page::parse(address).expect(address))).expect("JSON");
        let (_, first) = Host::<Shown>::start(&flags).expect("flags");
        let mut dom = Dom::default();
        dom.apply(&patch::decode(&first).expect("patches read back"));
        Drawn { dom }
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
            Shape::Element { attrs, .. }
                if attrs.get("class").is_some_and(|c| c.split(' ').any(|word| word == "prosopon-item-open")) =>
            {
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
    let desk = open("/", (412, 870));
    let home = Drawn::of(&desk, "/").page();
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
        rows, 3,
        "a claim stands once in a list: among the goal's, among what moved last, by its three results, and among them all"
    );
    assert!(home.contains("0.30 to 0.90 by 3 results, last 25 September"), "{home}");

    let sheet = desk.told(&Page::parse("/").expect("the list"));
    let every = sheet.parts.iter().find_map(|part| match part {
        Part::Every { rows, .. } => Some(rows),
        _ => None,
    });
    let every = every.expect("every claim");
    assert_eq!(every.len(), 11);
    let golden = golden();
    assert_eq!(golden.len(), 10, "one claim of the eleven is composed, and its belief is an interval");
    for (name, belief) in golden {
        let href = format!("#/claim.{name}");
        let facts = every.iter().find_map(|row| match row {
            Row::Item { facts, to: To::Page { href: to }, .. } if *to == href => Some(facts),
            _ => None,
        });
        let facts = facts.unwrap_or_else(|| panic!("{name} is not listed"));
        let shown: f64 = facts.rsplit(", ").next().and_then(|b| b.parse().ok()).expect(facts);
        assert!((shown - belief).abs() < 0.0056, "{name}: the page says {shown} and the command line {belief}");
    }

    let page = |address: &str| Drawn::of(&desk, address);
    // A result of a lineage that has counted already, and a claim that the goal does not name.
    let claim = page("/claim.saves_energy");
    assert!(
        claim
            .page()
            .contains("The observation on 27 September came out for the claim, but counts with an earlier result")
    );
    // A claim leads to its evidence, and the evidence back to its claim.
    assert!(claim.page().contains("cold-1, in cold: 0.63 to 0.90"));
    assert!(claim.links().contains(&"#/claim.saves_energy/evidence.A".to_owned()));
    let evidence = page("/claim.saves_energy/evidence.A");
    for words in
        ["came out for the claim: from 0.30 to 0.46", "it should hold 8 times in 10", "It held.", "by engineer"]
    {
        assert!(evidence.page().contains(words), "{words} is not in\n{}", evidence.page());
    }
    assert_eq!(evidence.links(), ["#/claim.saves_energy", "#/run.mild-1", "#/run.stock-mild", "#/run.mild-2"]);
    assert_eq!(
        page("/claim.one_number").links(),
        ["#/claim.few_real_days", "#/claim.attic"],
        "its way to the goal, and what stands beside it"
    );
    assert!(
        page("/claim.worth_it").all("prosopon-sentence")[1]
            .ends_with("As things stand, it adds next to nothing to the goal.")
    );

    // The same objects read at another instant, and without a writer: the numbers of the example's earlier tables.
    let earlier = page("/claim.saves_energy?at=2026-09-11T00:00:00");
    assert_eq!(earlier.all("prosopon-sentence")[0], "About as likely as not, 0.46");
    assert!(earlier.page().contains("The savings come from a lower set point"), "the rival stands beside the claim");
    assert_eq!(page("/claim.trains_in_an_hour?at=2026-09-21T00:00:00").all("prosopon-sentence")[0], "Likely, 0.77");
    assert_eq!(
        page("/claim.trains_in_an_hour?at=2026-09-21T00:00:00&without=assistant").all("prosopon-sentence")[0],
        "About as likely as not, 0.40"
    );

    for (address, words) in [
        ("/claim.none", "This store holds no claim none"),
        ("/claim.attic/evidence.none", "This store holds no evidence none on the claim attic"),
        ("/claim.attic/evidence.A", "This store holds no evidence A on the claim attic"),
    ] {
        let said = page(address).all("prosopon-sentence");
        assert!(said[0].starts_with(words), "{address}: {said:?}");
    }
}

/// A claim's address that somebody kept opens that claim, with the list over its window, and another reading of one store
/// fetches nothing.
#[test]
fn a_kept_address_of_a_claim_opens_it() {
    for address in ["/claim.saves_energy", "/claim.saves_energy?at=2026-09-11T00:00:00&without=assistant"] {
        for size in [(412, 870), (1440, 900)] {
            let mut desk = open(address, size);
            assert_eq!(desk.stage.desktop().focused().print(), address);
            let drawing = desk.stage.drawing();
            assert!(drawing.windows[0].names.len() == 2, "{address}: the list is over the claim's window");
            assert!(desk.wanted().is_empty(), "{address}: the store is read once");
            let again = desk.stage.arrives(address, None, Front::Windows);
            let mut reopened = open(&again, size);
            assert_eq!(reopened.stage.arrives(&again, None, Front::Windows), again, "the desktop's address reads back");
        }
    }
}

/// A row that names another claim opens it in a window of its own, and the list marks what is open.
#[test]
fn a_claim_named_by_a_claim_opens_beside_it() {
    let mut desk = open("/claim.one_number", (1440, 900));
    let from = "/claim.one_number".to_owned();
    let Followed::Leads { press, .. } = desk.stage.followed(&from, "/claim.attic") else { panic!("no link") };
    desk.stage.pressed(&press).expect("a window opens");
    assert_eq!(desk.stage.drawing().windows.len(), 2);
    let marked = desk.told(&Page::parse("/").expect("the list")).parts.iter().any(|part| match part {
        Part::Every { rows, .. } => {
            rows.iter().any(|row| matches!(row, Row::Item { to: To::Open { href }, .. } if href == "#/claim.attic"))
        }
        _ => false,
    });
    assert!(marked);
    // ↓ turns the claim to the next one that is not open.
    let turns = serde_json::to_value(Beside::of(&desk).line.turn).expect("JSON");
    assert_eq!(turns["type"], "Among", "{turns}");
    let next: Press = serde_json::from_value(turns["next"].clone()).expect("a claim after it");
    desk.stage.pressed(&next).expect("it turns");
    assert_eq!(
        Value::from(desk.stage.desktop().focused().print()).as_str().map(|a| a.starts_with("/claim.")),
        Some(true)
    );
}

/// An address that names no place leaves the desktop as it was, and the first window reads the store that it names.
#[test]
fn an_address_is_read_as_it_is_written() {
    for address in [
        "/",
        "/?without=a",
        "/claim.warm?store=gh:owner/repo/dir&at=2026-09-11T00:00:00&without=a&without=b",
        "/claim.a%2Fb%3F%7Ec%20d/evidence.%C3%A9",
        "/claim.warm?store=https://example.org/a%7Eb%26c/",
    ] {
        assert_eq!(Page::parse(address).expect(address).print(), address);
    }
    for address in ["/claims", "/evidence.A", "/claim.a/b", "/?at=yesterday", "/?colour=red", "claim.warm"] {
        assert!(Page::parse(address).is_none(), "{address}");
    }
    assert_eq!(Reader::of("/claims?store=gh:owner/repo").store.as_deref(), Some("gh:owner/repo"));
    // An instant that does not read leaves the named store, and not the one beside the page.
    let address = "/claim.warm?store=gh:owner/repo&at=yesterday";
    let desk = Desk::open(None, address);
    let first = desk.stage.desktop().focused();
    assert_eq!((first.print().as_str(), first.reader.at), ("/?store=gh:owner/repo", None), "{address}");
    let mut desk = open("/claim.attic", (412, 870));
    for nowhere in ["/nowhere", "/?at=yesterday"] {
        assert_eq!(
            desk.stage.arrives(nowhere, None, Front::Windows),
            desk.stage.arrives("/claim.attic", None, Front::Windows)
        );
    }
}
